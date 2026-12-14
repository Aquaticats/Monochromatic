# Second-pass reads of the alpha releases: what each confirmed

What the second pass over each alpha release of this package confirmed with the
released binaries,
one section per release,
what a read found where a round acted on its findings,
and what this machine showed of the one condition a Medium finding needed.

Status:
**unapproved and non-final**.
Written by the coordinating session from the second passes' reports.
Each pass was another agent of the same vendor,
so a second pass and not an independent review,
and each is named by the release it read.
Every figure below is one that pass measured.
What each confirmation says about the tool's own behaviour stands in this
package's `README.md`;
this file holds only what the released binaries themselves showed,
on fixtures with real kills.

## Launcher startup at 2026-12-14T00:30:03+00:00

First shipped in [`0.2.7-alpha.49`](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-mpm-shadow-v0.2.7-alpha.49).
Codex checked the candidate with a source review by Pi on DeepSeek.
The results await owner review.

- `0a259b2428` keeps the shadow identity controls aligned when replaying an archive.
  The shared source check passed with the sibling crates present.
- `2151da0eb4` reads a matching version from the lock by borrowing its strings.
  The complete JSON reader still decides whether a different version warrants a warning.
  An unpaired surrogate,
  an overflowing number or deeply nested unrelated data can survive a partial read.
  The full reader suppressed the warning in each of those cases.
  The malformed input tests compare the decision against the full reader.
- The launcher formats a repair only for a rejected chain.
  A self-reference combined with an older lock used to announce a start and then refuse it.
  The binary control reproduced that output and passed after the warning moved.
  All 72 selected launcher checks passed.
  Release Clippy passed with and without the test features.

The [launcher measurements](../../../git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md#what-the-launcher-adds)
cover the repository and machine locks.

### Published launcher verification at 2026-12-14T00:48:52+00:00

Codex verified the four Linux archive checksums,
GitHub digests and workflow attestations against `f35ee8fd28`.
The musl programs had neither an interpreter nor shared library dependencies.
Both x86-64 programs reported `0.2.7-alpha.49` on the workstation.
The GNU executable had SHA-256 `13292df71ece6dd0d3c4fe3e783d21881d7e33ba219644eac301ea8773593df2`.
It matched the stable global command,
the eight repository launchers and the global Git launcher.
The machine lock has no mpm-shadow row.
Its exposed command resolves through the repository store's `current/mpm-shadow`.

## The alpha.14 pass: what held as claimed

The pass compared `0.2.7-alpha.14` with `0.2.7-alpha.13`.
Right as claimed:

- the exchange leaves no absence:
  none in 25 rounds on ZFS and on tmpfs,
  where `0.2.7-alpha.13` showed one in 3 and in 1 of 25,
  and 4 of 4 with its first rename slowed;
- an unfinished copy and another version's finished copy were never published;
- whether a refused start is repeated did not change;
- 53 command lines are identical between the two binaries.

## The alpha.14 pass: what this machine shows of `hidepid`

This machine ran `0.2.7-alpha.14` until `0.2.7-alpha.15` was installed at
2026-11-27T13:29.
`findmnt /proc` showed no `hidepid` here,
so the reading a live installer the reader cannot see gets was never met on
this host,
and the race a Medium finding needs is the one that needs a killed install's
leftovers and two installs at once.

## The alpha.15 read: what the released binaries showed

The pass compared `0.2.7-alpha.15` with `0.2.7-alpha.14`.
Shown with both released binaries on fixtures with real kills:

- a claimed finished copy that could not be published stays for the next
  install,
  which publishes it with no download;
- the copy a kill moved aside is not put back beside a live claim or a live
  staging name;
- a recovery never publishes an older version beside a newer one in either
  toolchain root;
- each of the launcher's five start messages names the file that is missing or
  busy.

With no killed install behind a run,
nothing differs between the two releases but the version and the marker's text.

## The alpha.16 read: what the released binaries showed on fixtures with real kills

The pass compared `0.2.7-alpha.16` with `0.2.7-alpha.15`.
Shown with both released binaries on fixtures with real kills:

- the order of a recovery's last two steps,
  where a start in the window exits 127 on `0.2.7-alpha.15` and runs the newer
  version on `0.2.7-alpha.16`;
- the raced publish,
  where `0.2.7-alpha.15` ends 1 with both hidden copies kept and
  `0.2.7-alpha.16` ends 0 with the other install's copy as the version;
- every message of the round on a hidden name nobody can judge;
- all twelve text blocks of the README's section,
  byte for byte.

On input with nothing left behind,
38 commands compared between the two binaries differ in the version string
alone.

## The alpha.17 read: what the released binaries showed

The pass compared `0.2.7-alpha.17` with `0.2.7-alpha.16`.
It confirmed with the released binaries that:

- 38 commands on an input with nothing left behind differ in the version string
  alone,
  as the alpha.16 read found of its pair;
- a move of `current` that fails once and a put-back behave in
  `0.2.7-alpha.17` as in `0.2.7-alpha.16`;
- the README's blocks for a kill match what `0.2.7-alpha.17` prints.

## The alpha.19 read: what it found, and what the round after it changed

The pass compared `0.2.7-alpha.19` (release commit `1cd66ac8df`) with
`0.2.7-alpha.18` (release commit `39e60f48cc`),
with the two released binaries,
and by reading the code at both commits;
it built nothing.
Its report and transcripts lived in a scratch folder that expires a day after its last change,
so every figure below is restated from them here,
and stands without them.
The pass is another agent of the same vendor as some of this package's authors,
so it is a second pass,
not an independent review.

The round after it holds one control per change in
`src/toolchain/the_farm_removal_spares_and_names_tests.rs`
(the branch `fix/mpm-shadow-cli-mpm-shadow-alpha-19-read-two-installs-at-once-fail-neither-and-the-removal-names-what-it-keeps`).
The red each control shows is the released code's behaviour,
not the pass's:
every one was run with the release's own code in the tree and the fix taken out,
and eight of that file's controls failed then.
Each part below says which.

Status:
**unapproved and non-final**.
The owner declares completion.

### M-1: two installs at once still failed each other at two of the removal's three calls

The pass held one install with `strace` at a call of the removal while the other ran,
on `0.2.7-alpha.19` and on `0.2.7-alpha.18`.
Where the held install was stopped at its `lstat` of the other install's temporary link,
the other install renamed that name away,
and the held install exited 1 with
`toolchain install: exposure directory failed: cannot read <farm>/.thirdbin.tmp.<pid>.<start>.<ns>.<boot>: No such file or directory (os error 2)`
and `1 failed`.
Stopped at its `readlink` of an orphan,
it exited 1 with `cannot read the link <farm>/orphan: No such file or directory`;
stopped at its `lstat` of the same orphan,
with `cannot read <farm>/orphan: No such file or directory`.
The two races the earlier round had built,
at the unlink of an orphan and at the rename that gives a temporary link its name,
both ended 0 for both installs in the same runs,
so the release held its claim at one call of three.
The folder was right after each failure,
and a rerun passed.

Only the removal's own `unlink` read `NotFound` as "the other run took it";
the two reads before it failed the whole rebuild.

Changed:
the read of an entry's own metadata and the read of the link's target treat `NotFound` the way the
unlink does,
so the name leaves the pass unnamed and unremarked,
and the run that took it is the one that named it.

Controls:
`a_link_another_run_took_before_this_run_read_it_is_not_a_failure` and
`a_link_another_run_took_before_this_run_read_its_target_is_not_a_failure`,
each with a plant at the call the pass held.
On the release's code they fail with
`exposure directory failed: cannot read /.../orphan: No such file or directory (os error 2)` and
`exposure directory failed: cannot read the link /.../orphan: No such file or directory (os error 2)`;
with the fix they pass.
The unlink's control,
`a_removal_of_a_link_another_run_took_first_is_not_a_failure`,
already existed and still holds,
so all three calls now have one.
The plant is compiled out of every build that is not a test,
as the link write's own plant is
(`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).

### L-1: the removed temporary link's sentence claimed an author it cannot know

The pass planted a person's own dotted links of the temporary shape.
A link named `.notes.4190000.tmp` (a free number) and one named
`.mine.tmp.4190001.100.<this namespace>.<this boot>` were removed and named
`removed the temporary link ... which an install that ended left before it gave the link its name`,
which the tool cannot know:
nothing in the folder tells a person's link from an install's.

Changed:
the sentence says what the name is and what the run could show of the process it records:

```text
removed the temporary link <name> (it pointed at <target>), a name of the shape an install writes while it holds a link, and the process that name records is not running
```

The rule that removes such a link is unchanged;
only the sentence moved to what was seen.
Control:
`a_sync_says_of_a_removed_temporary_link_only_what_it_could_show`,
which fails on the release's sentence and passes on this one.

### L-2: a temporary link no run can judge stayed for ever and no line named it

The pass left `.ddd.tmp.<pid>.<start>.<other namespace>.<boot>` and
`.hhh.tmp.<pid>.0.<namespace>.<boot>` in a farm and ran an install,
`list` and `prune --toolchain --dry-run`:
the links stayed,
and no line named them.
A kill at the rename of a `current` move left
`.current.tmp.<pid>.<start>.<ns>.<boot>` in `<root>/fixtool/`,
and the next install,
a second one,
and a real `prune --toolchain` all left it too,
because the exposure folder is the only directory with a removal pass.

Changed:
the rebuild names each temporary link it cannot judge once per run,
and says what deleting it by hand would risk,
as `prune --toolchain` names a hidden copy:

```text
toolchain install: left the temporary link <name>: this run cannot judge the install its name records, so it is not removed, and deleting it by hand may make that install fail where it gives the link its name
```

Controls:
`a_sync_keeps_and_names_a_temporary_link_an_install_in_another_process_namespace_holds`,
`a_sync_keeps_and_names_the_earlier_builds_temporary_link`,
`a_sync_keeps_and_names_the_earlier_builds_temporary_link_while_its_number_is_held`,
`a_sync_keeps_and_names_the_temporary_link_of_a_run_that_could_not_read_its_own_place`;
all four fail on the release,
which left the names and said nothing.

Left:
the tool folders have no removal pass.
The README's part on the upgrade from a release that removes temporary links by number,
and this file's last section,
say what such a rule would have to prove.
`list` and `prune --toolchain` still say nothing about a temporary name in the exposure folder;
only `install` names one.

### L-3: the program's own link was kept for any install of any tool

The pass built a farm in which no `mpm-shadow` was installed,
and the link named `mpm-shadow -> <root>/fixtool/1.0.0/mpm-shadow`,
a file of that name inside another tool's install directory.
The rebuild kept it,
where the README says a program installed nowhere has its link removed.

Changed:
the link is kept only while it resolves into an install of `mpm-shadow` itself,
which is the program's own install directory below either toolchain root:
`<root>/mpm-shadow` for a release archive,
or `<root>/cargo/monochromatic-mpm-shadow` for the cargo route
(`env!("CARGO_PKG_NAME")`).

Controls:
`a_sync_removes_and_names_the_farms_mpm_shadow_link_into_another_tools_install` (red on the
release),
and four that hold the rest of the rule:
`..._that_resolves_nowhere`,
`..._to_a_program_that_belongs_to_no_install`,
`..._that_resolves_into_the_other_toolchain_roots_install`,
`..._that_resolves_into_the_cargo_routes_install`.
The pass found no test that held a removal of this link at all;
the first three of these now do.

### L-9: mixed releases, and an earlier name that records no namespace

The pass ran one install of each release against the other,
and one in a real second process namespace through a container that shared the farm:

- Released `0.2.7-alpha.18` held at the rename that gives its temporary link its name while
  `0.2.7-alpha.19` rebuilt the farm:
  the earlier remover took the live link and named it,
  and the held install exited 1 with
  `cannot place the link <farm>/thirdbin: No such file or directory`.
- Released `0.2.7-alpha.18` held at an orphan's unlink while `0.2.7-alpha.19` removed the same
  orphan:
  the earlier install exited 1.
- `0.2.7-alpha.19` in the container,
  its number free in that namespace,
  took the host's live `0.2.7-alpha.18` link `.thirdbin.<pid>.tmp` and named it as one an install
  that ended had left,
  which was false,
  while the host's install exited 1.

Changed,
in two parts:

- The README now says what an earlier release's remover still does,
  and that only a farm every session rebuilds with this release is past the window.
  This repository's lock has named `0.2.7-alpha.19` alone since 2026-11-27
  (commit `ba118ea127`),
  so this machine's own scopes are past it.
- An earlier release's name,
  and this build's shorter name for a run that cannot read its own boot or process namespace,
  record no process namespace at all,
  so no run can show that the process they name wrote them,
  or was ever in this namespace.
  Both now stay and are named,
  and the process-number rule that judged them is gone with `the_number_is_held`.
  That is the rule a hidden copy's unjudgeable name already followed,
  which `README.md` states under "What a kill leaves and what the next install does about it".

### What a removal rule for the tool folders would have to prove

The pass's L-2 says a temporary link of any other atomic link write survives every run,
because the farm is the only directory with a removal pass:
`src/toolchain/install_support/the_atomic_symlink.rs` writes the same shape for the
`current` links (`src/toolchain/install_archive.rs`,
`src/toolchain/published_archive.rs`,
`src/toolchain/cargo_installs/which_version_runs.rs`),
the postinstall links (`src/toolchain/exposure/the_postinstall_steps.rs`),
the old-copy links (`src/toolchain/old_copy_apply.rs`) and the cargo links.
It is not this round's,
because a rule that removes them has to prove,
for each name:

- that the name is this tool's and not a person's:
  the shape alone cannot,
  which L-1 shows for the farm;
- that the install the name records has ended,
  by the four facts the name carries,
  and never by a guess,
  since a name from another process namespace or with no namespace at all names an install that
  may still be running;
- that the name holds no link a later step reads:
  `.current.tmp.<facts>` beside `<tool id>/current` is read by every launcher record and every
  version move,
  and the folder it sits in is a version directory's parent;
- which directories it may touch at all.
  `<root>/<tool id>/` and `<root>/cargo/<crate>/` are this tool's;
  `~/.local/bin`,
  `$CARGO_HOME/bin` and every checkout's `.cache/*-bin` are not,
  and a removal there would take a name this tool cannot show it wrote;
- that the two commands that read those folders agree:
  `prune --toolchain` already names what it leaves,
  so an install's pass would have to name the same names in the same words,
  or one of the two would hide the other's.

## The alpha.19 pass: the four sentences and the one name length this round took

Status:
**unapproved and non-final**.
The pass compared `0.2.7-alpha.19`
(release commit `1cd66ac8df`)
with `0.2.7-alpha.18`
(release commit `39e60f48cc`).
It was another agent of the same vendor as some of the authors,
so a second pass and not an independent review,
and it named its findings M-1 and L-1 to L-9.
The pass's own report and transcripts are scratch and expire a day after their
last change,
so what this round leaned on from them is restated here.
The section above holds the exposure folder's removal,
which another round took;
this one holds the sentences an install prints and one name length:
L-4,
L-5,
L-6,
L-7 and the part of L-8 about those sentences.
The exposure folder's removal
(M-1 and L-1,
L-2,
L-3 and L-9)
belongs to that other round,
`mpm-shadow-alpha-19-read-two-installs-at-once-fail-neither-and-the-removal-names-what-it-keeps`,
and this section says nothing about it.

Each finding was reproduced before anything changed,
by a control that fails on `main` for the reason the finding gives,
and each control was then proved to fail again by planting the old behaviour
back.
The released binaries the pass used are not in this round's hands,
so the released-binary evidence for every finding below is the pass's own
transcripts,
quoted where they matter,
and every red named here is a control run on this branch.

### L-5: the added target's sentence named a listing this release never asks

`0.2.7-alpha.18` asked `rustup target list --installed` for a target,
and `0.2.7-alpha.19` asks `rustup component list --installed` and reads the
target from its `rust-std-<triple>` line.
The sentence an install prints for a target it added was left as it was,
so it named a command the run never made:

```text
toolchain install: rust: nightly-2026-11-16 was already installed; added the declared target aarch64-linux-android, which `rustup target list --installed` did not show
```

A person who read that line and ran the named command found a different answer
from the one the sentence said it would give.
The sentence now names the listing the run asked and the line of it the target
was looked for in:

```text
toolchain install: rust: nightly-2026-11-16 was already installed; added the declared target aarch64-linux-android, which the `rust-std-aarch64-linux-android` line of `rustup component list --installed` did not show
```

A component's sentence was already right and is unchanged.
Control:
`the_sentence_for_an_added_target_names_the_listing_this_release_reads`,
which also holds that no sentence names `rustup target list --installed` and
that the run asks no such listing.
Proved to fail by putting the old sentence back:
it failed with the two texts above side by side.
Run at the user boundary on a build of this branch:
`install --frozen-lockfile` in a throwaway scope with a stand-in `rustup` printed
the new sentence,
exit 0.

### L-6: two sentences promised more than every state keeps

The first is the README's line about the copy a failed publish keeps:
"that copy is the one the next install publishes".
It does not hold for a copy whose hidden name belongs to another process
namespace,
which no install there judges,
nor once a newer version of this repository's tool is installed,
which leaves the copy hidden.
The README now says which run publishes the copy and names both conditions,
and the sentence itself (quoted in full in the README's block) already said
both.

The second is the warning a failed recovery becomes.
That warning is printed by the run whose own install then put the version at its
name,
and it ended with the sentence the six failed-publish messages end with,
whose first half offers a publish of the kept copy while the version's name
holds no finished copy.
That run had already made that half impossible:
what a later install does from there is remove the copy as a second one.
The warning's sentence before:

```text
A later install of that version publishes that copy without downloading when the version's name holds no finished copy by then, and removes it as a second finished copy when that name holds one; it acts on that name in this process namespace and after a reboot, but an install in another process namespace does not judge that name and leaves the copy where it is, and prune --toolchain prints that name and what deleting it costs; a newer version of a tool this repository publishes, installed by then, leaves that copy hidden, because an older repository tool is never kept
```

and after:

```text
A later install of that version removes that copy as a second finished copy, because the version's name holds a finished copy by then; it acts on that name in this process namespace and after a reboot, but an install in another process namespace does not judge that name and leaves the copy where it is, and prune --toolchain prints that name and what deleting it costs; a newer version of a tool this repository publishes, installed by then, leaves that copy hidden, because an older repository tool is never kept
```

The six failed-publish messages keep the longer sentence,
because both of its halves are true of them.
Control:
`a_failed_claim_says_what_a_later_install_does_with_the_finished_copy_it_named`
holds the warning's words and that they do not offer a publish that state has
ruled out;
`a_run_that_publishes_after_a_failed_recovery_says_what_it_then_did` and the
five controls of the messages hold the rest.
Proved to fail by putting the longer sentence back in the warning:
it failed with both texts above.

### L-7: an install waited on `rustup` with no word, and the README named the wait for `list` only

No deadline ended a wait for a program's answer when this section was written,
and that was on purpose:
a cut-off would tell a person a toolchain's parts could not be read when
`rustup` was merely slow.
Since 2026-11-30 the two read-only `rustup` questions do end at a deadline,
by the owner's answer of that day,
and every other program's wait is unchanged;
the measurement and the bound are in `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
What was missing was any word while it waited,
so a run that was stuck and a run that was working looked alike,
and the README named the wait for `list` alone
although `install` waits the same way and the release added one more question
per Rust row.

Every program a toolchain command runs through the runner is now waited on
through one function,
and when a wait passes 2 s it prints one line on standard error,
once,
however long the wait lasts:

```text
mpm-shadow: still waiting for `rustup component list --installed --toolchain nightly-2026-11-16` to answer, 2.0 s after this command started it; no deadline ends that wait
```

The bound is not a deadline and ends nothing.
It comes from what an ordinary answer costs,
measured on 2026-11-28 with three arms interleaved in each of 40 rounds:

- this machine's `rustup 1.29.3` answering `--version`,
  which is the read-only call class the real program was timed on:
  4.39 ms at the median,
  45.61 ms at its slowest,
  and its slowest sample was 10.4 times its median,
  which is the spread this
  machine showed;
- a stand-in answering `which --toolchain <channel> rustc`:
  12.85 ms at the median,
  26.58 ms at its slowest;
- the same stand-in answering `component list --installed`:
  12.63 ms at the
  median,
  26.28 ms at its slowest.

So 2 s is 44 times the slowest answer a real `rustup` gave in that round,
which is the control's 45.61 ms,
30 times the slowest sample of the two stand-in arms,
157 times the mean of their two medians,
and above the whole `list` command the README's own earlier measurement took
(20 to 116 ms).
Those last two stand-in factors were written here as
"75 times the slowest ordinary question and 157 times the median of the two questions",
which they are not:
this round timed no real `rustup` at either question,
so the slowest ordinary question it had a figure for was the control's 45.61 ms,
and the median of the two questions had no real figure at all.
Corrected on 2026-11-30 by the round that gave the two questions their deadline,
which measured both of them on this machine:
`doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
The stand-in stands for `rustup`'s answer and says so;
no claim about a real `rustup` rests on it.

Controls:
`a_wait_that_passes_the_bound_says_what_is_being_waited_for`,
`a_wait_that_outlasts_the_bound_twice_is_still_named_once`,
`a_wait_that_ends_within_the_bound_is_silent`,
`a_programs_whole_output_is_read_even_when_it_is_larger_than_a_pipe`,
`the_shipped_bound_is_far_above_an_ordinary_answer`,
and `the_shipped_runner_names_a_program_whose_answer_passes_the_bound`,
which starts the shipped runner in a process of its own and reads the line from
its standard error.
That last one was added because the others pass their own bound:
with `A_WAIT_LONGER_THAN_ORDINARY` raised to an hour every earlier control stayed
green,
and only that one failed.
At the user boundary,
a run of this branch's build against a stand-in `rustup` that did not answer
printed the line once and then the answer.

Whether a deadline should end such a wait,
and at what bound,
was not decided here:
the owner decided it on 2026-11-30 for the two read-only `rustup` questions alone,
and the round that built that decision measured both questions and wrote the bound down beside its derivation.

### L-4: a declared bin of 186 bytes or more failed every install

Every exposure link is written under
`.<bin>.tmp.<process id>.<start time>.<namespace>.<boot>`
and renamed over the bin's name,
so the temporary name carries about seventy bytes more than the bin.
`0.2.7-alpha.18` wrote `.<bin>.<process id>.tmp` and linked a 240-byte bin;
`0.2.7-alpha.19` fails such a link with
`cannot link <the temporary name> to <the target>: File name too long (os error 36)`,
naming a name no plan holds and no person wrote.
The pass measured the edge at 185 bytes linked and 186 bytes failed.
That is the failure this check replaces;
the length at which the check refuses is a different number,
written below with the commands it reaches.

The name is now judged where the plan is read,
before any download or link write,
against the longest name asked of the file system the exposure folder is on
(`statvfs`,
so a file system holding 143 bytes and one holding 255 each answer
for themselves).
The reserve a temporary name adds is the widest each of its fields can be under
its own type
(a `u32` process number,
a `u64` start time,
a `u64` namespace and the boot
identifier's 36 bytes),
95 bytes,
so on a 255-byte file system a bin name is at most 160 bytes.
The edge is 160 and 161:
measured on 2026-11-28T06:46:53-05:00 with the released `0.2.7-alpha.20`
on a fixture whose plan and lock declare one `rust` row,
a bin of 160 bytes installs and every command run exits 0,
and a bin of 161 bytes is refused.
The refusal names the plan file,
the row,
the bin,
the limit the file system
gave,
the temporary name it cannot hold,
and the two ways out:

```text
mpm-shadow: the toolchain plan <plan file> declares the bin "<bin>" of rust, 186 bytes long, and the file system of the exposure folder <folder> holds names of at most 255 bytes, so the `.<bin>.tmp.<process id>.<start time>.<namespace>.<boot>` name its link is written under before it is renamed (at most 281 bytes for that bin) cannot exist there: a bin name that folder can hold is at most 160 bytes, so declare a shorter exposed name in `bins` and the program's own name in `options.binAliases`, or run this scope from a file system whose names hold more bytes
```

The command exits 2,
the code for a plan that cannot be used.
The name is refused wherever the plan is read through the reader that carries the check,
which was measured on 2026-11-28T06:46:53-05:00 with the released
`0.2.7-alpha.20` against a plan declaring a 161-byte bin:
`install`,
`install --lockfile-only`,
`list`,
`update`,
`outdated` and
`verify-archive` exit 2 with the refusal and nothing on standard output,
and `bin` (plain and `--json`),
`prune`,
`prune --toolchain`,
`--version` and `--help`
run as before.
`bin` and `prune --toolchain` never read the plan through that reader,
so a person whose plan holds such a bin can still print the exposure folder and the IDE file;
`bin --json` does open the plan,
through the plain reader that does not carry the check,
which the alpha.21 read measured and this round corrected
(its L6,
and the entry for it in the section below):
`bin` opened the plan no time,
`bin --json` once,
and `install --lockfile-only --frozen-lockfile` once,
under a tracer that also saw that command open the lock twice.
the commands that cannot run are the ones that read the plan,
which is the cost of putting the check there;
the way not taken is a shorter temporary name,
which gives up the identity the name carries:
which process,
which start of it,
which namespace and which boot wrote the link,
the facts a later rebuild needs to tell a link an install still holds from one an
install that ended left.
The owner has that veto open.

Controls:
`a_bin_the_folder_cannot_hold_is_refused_naming_the_row_the_bin_and_the_limit`,
`reading_the_plan_refuses_a_bin_the_exposure_folder_cannot_hold`,
`the_question_is_put_to_the_nearest_directory_that_exists`,
`a_plan_whose_bins_fit_the_exposure_folder_is_accepted`,
and the positive control of the failure this replaces,
`a_name_at_the_limit_is_written_and_one_byte_more_fails_with_the_systems_own_error`,
which writes a real link whose temporary name is exactly the longest name the
file system holds and one byte past it,
and reads `File name too long` with the temporary name in it from the system.
Refused at the user boundary:
`install --frozen-lockfile` on a scope whose plan declares a 186-byte bin
printed the refusal and exited 2.

### L-8, the part about these sentences: three controls that did not exist

The other three parts of L-8 belong to the round that owns the removal.
Here the finding was that no control held the sixth failure an install's publish
can reach
(the two-rename fallback whose second rename fails and whose put-back fails after
it),
and that nothing drove the kept copy into the two states the sentence names
beside the next install's own namespace:
another boot,
and a newer version of this repository's tool installed by then.

The plant that answers a rename now has a field of its own for the put-back that
fails after the refused rename,
which is what that sixth arm needs,
and three controls were added:

- `both_renames_failing_says_what_a_later_install_does_with_the_kept_copy`,
  which reads the sixth message's own words and then runs the install that
  follows,
  which publishes the copy without downloading;
- `a_copy_under_a_name_from_an_earlier_boot_is_published_by_the_next_install`,
  which puts the kept copy under a name carrying a boot identifier this machine
  is not running,
  and shows the next install publishes it;
- `a_newer_version_installed_leaves_the_kept_copy_hidden`,
  which finishes a newer version in the same root and shows the next install
  says `left the finished copy ... because 0.2.2 is installed and an older
  repository tool is never kept`,
  downloads nothing and leaves the copy.

Each was proved to fail by planting the behaviour it guards:
the sixth message's text replaced by the fifth's,
a name of another boot answered as unjudgeable,
and the recovery allowed to keep an older version.

## The alpha.20 read: what it found, what this round changed, what stays open (read begun 2026-11-28T06:18:35-05:00)

Status:
**unapproved and non-final**.
Written by the round that answered the read,
not by the read itself.
The read was a second pass by Claude Sonnet,
the same vendor as some of this package's authors,
so it is not an independent review;
its report and transcripts lived in a scratch folder that expires a day after
its last change,
so every figure taken from it is restated here as a fact,
and this section is what a later reader has.

The read compared the released `0.2.7-alpha.20` with `0.2.7-alpha.19`
(`monochromatic-mpm-shadow-v0.2.7-alpha.20` and `...-alpha.19`,
`x86_64-unknown-linux-gnu`):
the binaries' SHA-256 values are
`4269ffeaca702bd4eb63204b7d5ef963ae690aa1ca4eec0ee0fc00b9b9ddc58d` and
`3305ddff09ec99775d1db7d22e05cc9f96316421073a7ea294bf49e86ffdfe12`,
and the alpha.20 archive's is
`7a12d5df3173bb45f713f9f673db7621b7af3c4c5bb5d49e26930bf239d41a46`,
the value the lock's `linux-x64` row recorded.
This round downloaded the same two archives and checked both hashes before
running anything,
so its fixtures and the read's used the same binaries.

Every run of either released binary,
and of this branch's build,
went through `systemd-run --user --scope --slice=agent-work.slice` with
`MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`,
with a throwaway `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `PATH`,
no `DBUS_SESSION_BUS_ADDRESS`,
and a stand-in `rustup` (a Node script with the
bare name `rustup` on `PATH`,
which logs every call it is given).
Every run that was expected to abort was started through
`prlimit --core=0`,
so no core dump was stored.
No network was reached and no real `rustup`,
`cargo`,
`pnpm` or `go` was
started:
the stand-in stands for each,
and no claim below about a real
`rustup` rests on it.

### F-M1: the wait line ended the whole install when standard error refused it

Changed:
`src/toolchain/runner.rs` now writes the wait line through one new writer,
`src/notices.rs` `say`,
which drops whatever the write answered,
instead of `eprintln!`,
which panics on a write error;
this crate's release profile sets `panic = "abort"`,
so the panic was `SIGABRT`.
The same writer now carries every other notice this crate says about its own
work (the list is below).

Reproduced with both released binaries on a fixture whose plan and lock hold one
`rust` row whose toolchain the stand-in answers,
with the stand-in's `which` taking 3 s,
so the wait passes the shipped 2 s bound:

- standard error a file (the control arm):
  both releases exit 0,
  both call the stand-in twice,
  and alpha.20 prints the wait line twice (314 bytes on standard error) while
  alpha.19 prints nothing;
  standard error `/dev/full` (open,
  answering `ENOSPC`):
  alpha.19 exits 0 after 2 calls;
  alpha.20 ends with `SIGABRT` 2.048 s after the start,
  having called the stand-in once,
  with nothing on standard output;
- standard error a pipe whose read end this side closed at 0.5 s (`EPIPE`):
  alpha.19 exits 0 after 2 calls;
  alpha.20 ends with `SIGABRT` 2.057 s after the start after one call;
- standard output and standard error one pipe whose reader left at 0.5 s:
  both releases end with `SIGABRT`,
  alpha.19 at 6.1 s after both calls and alpha.20 at 2.056 s after one,
  which is a second,
  older defect (see "What stays open",
  the last item).

This branch's build in the same four states:
0 in the first three (twice two calls,
the wait line written in the control arm)
and `SIGABRT` only in the fourth,
where it is the report on standard output rather than a notice that the stream
refuses.

Controls:
`a_wait_notice_a_full_standard_error_refuses_does_not_end_the_command` and
`a_wait_notice_a_departed_reader_refuses_does_not_end_the_command`,
each of which starts the shipped runner in a process of its own with a standard
error of one of those two kinds and asserts the fixture ran and passed.
Both are green now;
with `notices::say` put back to `eprintln!` both fail,
the fixture's own process ending 101 with the panic
that the shipped release build turns into `SIGABRT`.

#### Every other notice this crate says while it works

Each line below was an `eprintln!` in `0.2.7-alpha.20`
(line numbers are the release's),
and each now goes through `notices::say`:

  `src/toolchain/runner.rs:339-341`,
  `say_on_standard_error`:
  the wait line.
  It ended an install in the two stream states above.
  The line numbers name that release;
  after the split of 2026-11-30 by commit `48aa903362`,
  the writer lives in `waiting_for_a_program.rs` of that folder.
  `src/toolchain/commands/what_every_verb_prints.rs:112`,
  `warn_older_locks`:
  the older-lock warning that `install --lockfile-only`,
  `update`,
  `outdated`
  and `bin` print and then succeed.
  Measured at the user boundary on a machine-global scope whose lock pins
  `0.2.7-alpha.19` while `0.2.7-alpha.20` is installed:
  `bin --global` on alpha.20 wrote its 215 bytes of JSON on standard output,
  then met `ENOSPC` on the warning and ended `SIGABRT`;
  this branch's build exits 0 with the same JSON and no warning.
- `src/toolchain/archive_staging.rs:493`:
  the warning that a policy refused the one-exchange publish,
  after which the install goes on in two renames and succeeds.
- `src/toolchain/prune_cargo/the_prune_itself/the_hidden_installs_it_names.rs:278`:
  the line naming a hidden copy `prune --toolchain` cannot judge and leaves,
  after which the prune goes on and ends 0.
- `src/prune.rs:198`:
  the line for a cached copy that could not be deleted,
  which the function's own doc says must not change the run's exit code.
- `src/shim.rs:334`:
  the line that says a start was refused for lack of processes and then
  succeeded,
  printed before the child is waited for.
- `src/shim.rs:397`:
  the post-run cleanup summary,
  printed before the shadow returns mpm's own
  status.
  `src/toolchain/launcher/starting_it.rs:179`,
  `:187`:
  the two lines saying why a lock could not be read,
  printed before the tool is
  started.
- `src/toolchain/launcher/starting_it.rs:280`:
  the older-lock warning a launcher prints before it replaces itself with the
  program.
- `src/toolchain/launcher/starting_it.rs:288`:
  the warning that a launcher record could not be rewritten,
  printed before the
  start.

Left as `eprintln!`,
because the command is already failing and the line is its
failure report rather than a courtesy:
`src/toolchain/commands/what_every_verb_prints.rs:68` (`report`),
`src/cli.rs:256` (neither `CARGO_HOME` nor `HOME` is set),
`src/shim.rs:476`,
`:497`,
`:504`,
`:536` and `:542` (the shadow's start
refusals and failures),
`src/toolchain/launcher/starting_it.rs:294`,
`:312`,
`:316`,
`:326`,
`:330`,
`:333`,
`:374` and `:378` (a launcher's refusals and missing program),
and `src/toolchain/prune_cargo/the_prune_command.rs:53` and `:80`.
The statuses those lines end with differ:
`src/shim.rs:476` is the arrival stop and ends 2,
not 126 or 127,
which the alpha.21 read corrected
(its L5,
and the entry for it in the section below);
the other four shadow lines end 127,126,
126 and 126,
and the ten launcher lines end 126 or 127.
In those states a stream that refuses the line turns a documented failure into
`SIGABRT`,
which is a change of the reported status and not of the outcome;
the alpha.21 round brought all seventeen through the one writer,
so the status is the failure's own however the stream answers
(its L1).

### F-L2: the refused bin names and the commands that refuse them

Changed:
the record,
not the code.
The release's behaviour is right and the record named the wrong commands.

Measured on 2026-11-28T06:46:53-05:00 with the released `0.2.7-alpha.20`,
on a fixture whose plan and lock declare one `rust` row:

  a bin of 160 bytes:
  `install --lockfile-only`,
  `install --frozen-lockfile`,
  `list`,
  `update`,
  `outdated` and `bin` exit 0;
  `verify-archive` exits 2 for an absent artifact,
  which is its own refusal.
  a bin of 161 bytes:
  `install --lockfile-only`,
  `install --frozen-lockfile`,
  `list`,
  `update`,
  `outdated` and `verify-archive` exit 2 with the plan
  refusal and nothing on standard output;
  `bin` exits 0 and prints the exposure folder,
  and `prune --toolchain --dry-run` fails on the fixture's absent `.git`
  rather than on the plan,
  so neither of those two reads the plan.

The record's L-4 section said `list`,
`update`,
`install --lockfile-only` and
`bin` refuse,
and left out `outdated` and `verify-archive`;
it now names the measured set and says that `bin` and `prune --toolchain` never
read the plan through the reader that carries the check.
The same section said the pass measured the edge at 185 bytes linked and 186
failed without saying that 186 is the failure the check replaces rather than the
length the check refuses;
it now says both,
with 161 as the first refused length.

### F-L4: "every rebuild names it once" and a rebuild that stops

Changed:
the record,
not the code.

The rebuild's pass stops at the first removal that fails,
and a control holds that:
`a_run_names_the_removals_it_made_before_a_later_one_failed` plants two orphan
links,
refuses the second removal with `EIO`,
and asserts that the second link is still there afterwards,
which can only be true if the pass stopped.
So the sentence "every rebuild names it once" was the side that was wrong.
`README.md` and the module doc of
`src/toolchain/exposure/the_links_no_row_declares.rs` now say that a rebuild
names the names it reached before that removal and that the next install names
the ones after it.
The pass stops at a failing read as well:
a removal is one of four calls that end it
(the directory's own entry,
the entry's metadata,
the link's target,
the removal),
which the alpha.21 read measured and this round corrected
(its L7,
and the entry for it in the section below):
with the orphan's `readlink` answering `EIO`,
`install --frozen-lockfile` exited 1 with
`exposure directory failed: cannot read the link <farm>/aaa-orphan: Input/output error (os error 5)`
and left both planted names in the folder.
`README.md` and that module doc now say "a failing read or removal" here.

The kept names a rebuild did reach survive a later failure:
`report.exposure_links_left` is assigned before the failure is recorded,
so a run that fails after judging a name still prints its line.

### F-L5: the doc comment of `the_link_the_farm_keeps`

Changed:
the code's comment,
not its behaviour.

The comment said a link into another tool's install directory,
a superseded version,
or a dead installer's staging directory is not kept;
the code keeps the last two and removes the first,
because the question it asks is which install directory the resolved file sits
in and never which version it is.
`README.md` already said exactly that ("A rebuild keeps it while it resolves
into an install of `mpm-shadow` in either toolchain root"),
and the test
`a_sync_keeps_the_farms_mpm_shadow_link_that_resolves_into_the_cargo_routes_install`
holds the two install directories the code compares.
The comment now says what the code does and why the version does not matter.
The read's two planted states (a link onto an older version directory,
and one
onto a `.staging` copy inside the program's own install directory) are still
kept,
and no test holds either;
that is in "What stays open" as the item
"The farm link's two kept states no test holds",
which this round added because the alpha.21 read could not find the item this
sentence pointed at (its L8).

### F-L10: "every program a command starts" is wider than the code

Changed:
the record,
and one sentence of `README.md`.

Three starts do not go through the runner and print no wait line:
the shadow mode's start of the real `mpm` (`src/shim.rs:265`,
standard streams
inherited),
a launcher's replacement of itself with the program its record names
(`src/toolchain/launcher/starting_it.rs:91` and `:106`),
and the repository-link check's own program under its own deadline
(`src/toolchain/repository_link_cause.rs:242`).
Each is right:
a pass-through has nothing to report,
and the link check ends the program it started itself.
The record's L-7 section and the README's `list` bullet now say
"every program a toolchain command runs through the runner",
and the README names the three starts that do not.

### F-L11: three controls the records claimed and no test held

Added:
`a_sync_names_each_kept_temporary_link_once_in_name_order_after_the_removals_it_made`,
`a_bin_of_the_longest_fitting_length_is_accepted_and_one_byte_more_is_refused`,
and `the_shipped_bound_is_the_two_seconds_the_record_promises`.

Each was green with the code unchanged and red under the edit the earlier
controls passed:

- count and order of the kept lines:
  a second `left.push(name.clone())` fails the new control's count while the
  seven keep-and-name controls and the removal-order control stay green;
  printing the kept lines before the removal lines fails its order while the
  same eight stay green.
- the 160 and 161 byte edge:
  `bytes <= most` changed to `bytes < most` fails the new control while the five
  earlier controls of this check stay green.
  The control derives its edge from the file system's `f_namemax` and the
  check's own reserve,
  asserts the reserve covers the temporary name this machine writes,
  and refuses a two-byte-character name whose characters fit and whose bytes do
  not.
- the 2 s bound:
  `A_WAIT_LONGER_THAN_ORDINARY` set to 600 ms fails only the new control;
  `the_shipped_bound_is_far_above_an_ordinary_answer` (twenty times an ordinary
  answer) and
  `the_shipped_runner_names_a_program_whose_answer_passes_the_bound` both stay
  green.

Removing `left.sort()` alone still leaves the count-and-order control green on
this machine,
because its file system lists the two planted names in name order already;
the control's order assertion covers the sort only where a listing is unsorted,
and the report of this round says so.

## What stays open after the alpha.20 read

Seven items,
each with what the released binaries showed and what each answer would cost.
None is fixed in this round,
and the owner decides.

### A temporary link an earlier build wrote, or this build's shorter name, is named on every install for ever

Evidence:
a farm holding `.<name>.<pid>.tmp` (the shape `0.2.7-alpha.18` wrote) and
`.<name>.tmp.<pid>.<start>` (this build's shape for a run that cannot read its
own boot or process namespace) keeps those names through ten installs in a row,
each install printing one line per name;
`list` and `prune --toolchain` print nothing about them.
A reboot clears neither:
the name carries no boot,
so no run can show its
installer ended.
`0.2.7-alpha.19` removed such a name once no process held its number,
and said nothing about the ones it kept.
The writing of the shorter shape is not hypothetical:
a run whose read of `/proc/sys/kernel/random/boot_id` is refused writes
`.thirdbin.tmp.<pid>.<start>`,
and every install after it names it.
A person's own `.<name>.<n>.tmp` link joins the list.

Two answers:
remove such a name once the link's own modification time is older than this
boot's start time (`/proc/stat` `btime`),
which clears them at the first install after a reboot and keeps every name a
live install of another namespace may hold,
at the cost of one `btime` read and a rule that a link with no readable time
stays for ever;
or keep the shipped rule,
which never deletes what it cannot judge,
at the cost of one line per name on every install for ever,
a reboot included.
Ranking:
the `btime` rule > shipped keep-and-name > removal by free number,
because the first ends the lines without deleting anything a live install
holds,
and alpha.19's rule deleted a live install's link in another namespace.

### A bin name that is long only together with its folder is not refused

Evidence:
a scope directory 3907 bytes deep with a 100-byte bin (its link path 4029 bytes,
its temporary link's about 4099,
`PATH_MAX` 4096) fails the install with exit 1
and `cannot link <...>/.bbb...x.tmp.<...>: File name too long (os error 36)`,
which is the failure the check was written to replace;
`list` and `bin` exit 0.
The check asks `statvfs` for the folder's name limit and never the path limit.
Both releases behave the same way.

Two answers:
ask the kernel about the whole path as well (a link write's own `ENAMETOOLONG`
is the only question that covers every component,
so a dry construction of the
temporary path's length against `PATH_MAX` and the folder's own spelling would
be the check),
at the cost of a second rule that can refuse a scope whose folder is later
shortened;
or say in `README.md` that the check is of the name alone,
at the cost of leaving the deep-checkout failure where it is.
Ranking:
the README sentence > the path check,
because a path check that refuses a plan which links today is
what the read objected to at the name limit.

### The 2 s line also prints for programs that routinely run longer

Evidence:
a `rustup component add`/`target add` that takes 3 s prints one line per add
(on a fixture,
three adds printed at 2.09 s,
5.17 s and 8.20 s);
the same `rustup which ...` called twice by one install prints the identical
line twice,
each saying "2.0 s after this command started it".
The 2 s bound was measured on read-only questions (this machine's
`rustup --version` and a stand-in's `which` and `component list`);
the installers the same runner starts (`rustup component add`,
`target add`,
`cargo binstall`,
`pnpm add`) download for longer than that in an ordinary run.

Two answers:
one bound for read-only questions and a larger one for installers,
at the cost of two constants and a second measurement;
or one bound above the slowest ordinary installer,
at the cost of a wait on a stuck read-only question going unnamed for longer.
Ranking:
the two bounds > one larger bound,
because the questions differ by an order of magnitude and one bound must be
wrong for one of them.

### An install by `0.2.7-alpha.19` still fails beside one by `0.2.7-alpha.20`

Evidence:
with alpha.19 as the install that reads while alpha.20 runs,
alpha.19 exits 1 with
`cannot read <farm>/.thirdbin.tmp...: No such file or directory` (held at its
`lstat` of alpha.20's temporary link),
and at its `readlink` and its `lstat` of a killed install's leftover that
alpha.20 removes;
the held calls answer `ENOENT`.
Two alpha.20 installs fail neither,
and two alpha.19 installs fail each other,
which is the failure alpha.19's own read reported.
The repository's lock named `0.2.7-alpha.19` until
2026-11-28T04:44:29-05:00 and names alpha.20 since.

Two answers:
one sentence in `README.md` naming the alpha.19 window and that a session on
alpha.19 fails against one on alpha.20,
at the cost of nothing but words;
or a release note and a lock bump everywhere alpha.19 still runs,
at the cost of a release for a binary that no change here can fix.
Ranking:
the README sentence > the release,
because nothing in this crate can change what alpha.19's remover does.

### Two locks in one folder: an install removes a link the other just made

Evidence:
install A is held before its removal pass while install B,
whose plan and lock
declare one more tool,
links that tool;
A,
released,
removes the link as one "no row of the lock declares";
both exit 0,
and B's tool is unreachable until its next install.
The same in all four pairs of the releases.
The claim the removal's rule makes is about one lock,
so this is outside it,
and it needs two locks in one scope (a branch switch during an install,
or a
folder shared by trees with different locks).

Two answers:
say in `README.md` that two locks in one exposure folder are not supported,
at the cost of a state a person can reach without knowing;
or judge a name against every lock `git worktree list` reports,
at the cost of a `git` call in every install and a new failure mode when git
cannot answer.
Ranking:
the README sentence > the second lock set,
because the second adds a slow call to the common path for a state only two
concurrent sessions with different locks reach.

### A killed move of `current` leaves a temporary link nothing removes or names

Evidence:
`.current.tmp.<pid>.<start>.<namespace>.<boot>` in a tool folder stays through
the next install,
a second install,
`prune --toolchain --dry-run` and `list`;
no line names it,
in either release.
The record says the tool folders have no removal pass;
`README.md` says nothing about it.

Two answers:
one `README.md` sentence saying what such a name is and that it is left,
at the cost of nothing but words;
or a removal pass for the tool folders,
at the cost of the four proofs the record's earlier section lists
(is it this tool's name,
has its installer ended,
does a later step read it,
which directories may it touch).
Ranking:
the sentence > the pass,
because the pass has to answer four questions for names this tool's own writes
leave in folders that also hold other things.

### The report on standard output aborts when that stream refuses it

Evidence:
with standard output and standard error one pipe whose reader left 0.5 s after
the start,
`0.2.7-alpha.19`,
`0.2.7-alpha.20` and this branch's build all end
with `SIGABRT`;
the report lines go out with `println!`,
which panics on a write error as
`eprintln!` did.
The work the report describes has already finished there,
so the abort changes
what a caller learns,
not what happened.

Two answers:
write the report through a writer that drops the refused answer,
at the cost of a caller that cannot tell a report was refused;
or keep `println!`,
and say that a caller which stops reading its output ends
the command,
at the cost of a state a pipeline reaches without meaning to.
Ranking:
the sentences above are unasked for by the read;
the round left `println!` alone and put the choice here.

Closed by the alpha.21 round,
which took the first answer:
that round's M1 measured what this item's reasoning missed:
`install <tool>` writes the lines naming what it added to the plan after that
write and before the sync,
so the abort ended the command between two of its own steps,
with the plan changed and the lock and the tool folders untouched.
Every report now goes through the one writer in `src/notices.rs`,
which drops a write a stream refuses,
so the command ends with the status its work gave it;
what each report does when its write is refused is in the section below,
and `README.md` says it where a caller meets it.
The cost is the one named above:
a caller cannot tell a report was refused.

### The farm link's two kept states no test holds

Evidence:
a link onto an older version directory,
and one onto a `.staging` copy inside the program's own install directory,
are both kept,
which the alpha.20 read measured and the doc comment of `the_link_the_farm_keeps`
says;
no test holds either,
and the alpha.20 section's F-L5 pointed at an item here that did not exist
(the alpha.21 read's L8).

Two answers:
one control per state,
writing the link by hand below the toolchain root the way `the_farm_shadow_link`
writes an installed copy,
at the cost of two more fixtures in a file that already builds several;
or the doc comment alone,
at the cost of a claim no run holds.
Ranking:
the two controls > the comment alone,
because the states are one `fs::canonicalize` and one directory comparison
apart,
and a control is what tells a later edit of either.
Either is the owner's to choose;
this round added the item and no control.

## What this round did not run

- The six open items above were not re-reproduced:
  their states need a real second process namespace,
  a reboot,
  a deep checkout
  or two released binaries held at a call,
  and the read's own fixtures for them are the evidence restated above.
  `cargo binstall`,
  `pnpm add`,
  `uv tool install`,
  `go install` and a real
  `rustup`:
  every program the runner starts was a stand-in.
  A file system whose name limit is below 255 bytes:
  that needs a mount.
- The three quarters of the notice sites checked only by reading and by the
  shared writer's two controls:
  the older-lock warning was run at the user boundary,
  and the other nine sites were not
  (eleven sites in all;
  the alpha.21 read counted them and this figure corrected
  the seven the sentence first said,
  its L8).

## The alpha.21 read: the report that could not be written, the lines left on the aborting macro, and four controls (read begun 2026-11-28T08:07:35-05:00)

Status:
**unapproved and non-final**.
Written by the round that answered the read,
not by the read itself.
The read was a second pass by Claude Sonnet,
the same vendor as some of this package's authors,
so it is not an independent review;
its report and transcripts lived in a scratch folder that expires a day after its last change,
so every figure taken from it is restated here as a fact,
and this section is what a later reader has.

The read compared the released `0.2.7-alpha.21` with `0.2.7-alpha.20`.
This round downloaded the alpha.21 archive from the release and checked its SHA-256
(`255b0d58cf25c05888d22921e550db1c0ac7638c40f66592ba4c870d3fbc18af`,
the value the alpha.21 read recorded) before running it.
Every run of the released binary,
and of this branch's build,
went through `systemd-run --user --scope --slice=agent-work.slice` with
`MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and
`RuntimeMaxSec`,
with a throwaway `HOME`,
`XDG_DATA_HOME`,
`XDG_CACHE_HOME`,
`XDG_RUNTIME_DIR` and
`PATH`,
and every run expected to abort went through `prlimit --core=0`,
so no core file was stored.
No network was reached and no real `rustup`,
`cargo`,
`pnpm` or `go` was started:
the fixtures hold a stand-in for each,
and no claim below about a real program rests on one.

### M1: a refused standard output ended every command, and `install <tool>` between the plan write and the sync

Reproduced with the released `0.2.7-alpha.21`
on 2026-11-28T08:13:04-05:00,
on a fixture whose plan declares one `go` row and whose lock holds a digest:

```text
mpm-shadow install go:example.com/cmd/fixgo@v1.0.0 > /dev/full
status=134
stderr: thread 'main' (108961) panicked at ...: failed printing to stdout: No space left on device (os error 28)
plan diff: the entry go:example.com/cmd/fixgo was appended
lock diff: none
```

With a file as standard output the same command exits 1 with the plan and lock
disagreement on standard error,
which is the state this round's build now reaches with the stream refusing:

```text
status=1
stderr: mpm-shadow: the toolchain plan and lock disagree:
  toolchain.lock.json does not match its digest (...); it was edited by hand or by another tool
  go is in the plan but not in the lock
  go:example.com/cmd/fixgo is in the plan but not in the lock
restore toolchain.lock.json from version control, or delete it and run `mpm-shadow update`
plan diff: the entry go:example.com/cmd/fixgo was appended
lock diff: none
```

The sync ran,
which is what the status and that text say,
and the two lines naming the added entry were dropped.
With this branch's build and `/dev/full` the command exits 1 with the same
disagreement,
the same plan and the same lock.

Every other report of the release was measured the same day on a fixture of the
repository's own plan and lock,
with standard output `/dev/full` and with a file as the control arm:

  `bin`:
  134 on the release,
  0 on this build;
  a file:
  0 on both.
  `bin --json`:
  134 on the release,
  0 on this build;
  a file:
  0 on both.
  `list` with drift:
  134 on the release,
  1 on this build;
  a file:
  1 on both,
  so the drift verdict is the command's own again.
  `prune`:
  134 on the release,
  0 on this build;
  a file:
  0 on both.
  `--version`:
  0 on both,
  because clap's writer already dropped the answer.

Changed:
`src/notices.rs` is the one writer of a report,
`report` for text as given and `report_line` for one sentence,
and every `print!` and `println!` in the crate's source now goes through it
(seventeen lines across
`the_install_verb.rs`,
`the_bin_verb.rs`,
`the_list_verb.rs`,
`the_update_and_outdated_verbs.rs`,
`the_prune_command.rs`,
`what_every_verb_prints.rs`,
`cli.rs` and
`shim.rs`).
`README.md` has a section,
"When a stream refuses a write",
saying for each kind of word what happens and that the status stays the work's own;
the cost is named there and here:
a caller cannot tell that a report was refused.
Left:
`update` and `outdated` were not run in that state (they need the network),
and the same code path writes them;
`prune --toolchain` was not run in the state where it deletes and then prints,
which the read measured on the release.

### L1: the remaining failure lines on the aborting macro

The read reached sixteen of the seventeen `eprintln!` lines on both releases
and measured each ending its command with a documented status when standard error
is healthy and with `SIGABRT` when it refuses.
Changed,
for all seventeen:
`what_every_verb_prints.rs:68` (`report`),
`cli.rs:256`,
the five in `shim.rs` (the arrival stop,
no real `mpm`,
the nesting refusal,
the start failure and the failed wait),
the eight in `launcher/starting_it.rs`,
and the two in `the_prune_command.rs`
now go through `notices::say`.
The status is the failure's own whatever the stream answers,
which is the same change the notices got:
none of these lines is reachable by a command that otherwise succeeds,
as the read showed,
so the status and not the outcome is what the stream used to
change.
The module doc of `src/notices.rs` says that the writer carries a failure's
sentence as well as a courtesy line,
and `README.md` lists the three kinds of word it writes.
Controls:
`every_error_kind_a_stream_answers_returns_without_ending_the_process` answers
seven error numbers from a stand-in,
including `EIO`,
a quota error and a closed descriptor,
so a writer that panicked on any kind but `ENOSPC` and `EPIPE` fails it;
that stand-in is not a real stream and no claim about one rests on it.

### L2: the writer dropped a notice, or only its line end, on a healthy non-blocking stream

The read measured two losses on real pipes:
a notice lost where a non-blocking pipe was full and its reader drained later,
and a line whose end was lost where the pipe had room for the line alone.
Changed,
both:
`write_the_words` treats `EAGAIN` as "not now" and retries for at most `A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES`,
which is 1 s,
and a line and its line end are one write,
so a stream that cannot take the line with its end takes neither.
The bound's measurement,
in that constant's own comment:
twenty interleaved rounds of two arms on 2026-11-28T08:32:28-05:00,
one write of a 400-byte line each,
a full pipe whose writer waits for a reader that drains whole pages took 0.029 ms at the median and 0.082 ms at its slowest,
and the control arm,
the same write with the room already there,
took 0.024 ms at the median and 0.037 ms at its slowest,
so 1 s is about twelve thousand times the slowest wait measured (1 s over 0.082 ms),
about forty-two thousand times the control arm's median (1 s over 0.024 ms),
and about seventy-seven thousand times the 0.013 ms between that arm's median and its slowest sample (1 s over 0.013 ms).
The alpha.22 read below found the sentence this replaces ("about forty times the control arm's own spread,
whose slowest sample was 1.6 times its median") could not be recomputed from the two arms it quoted,
and every figure in this one shows its division.
Controls,
all on real pipes of this crate's own:
`a_write_a_full_non_blocking_stream_refuses_is_made_when_the_reader_drains`,
`a_line_is_never_written_without_its_line_end` (two arms one byte apart:
the line alone,
and the line with its end),
`a_write_no_reader_takes_gives_up_within_the_bound` (which also holds the constant at 1 s),
`a_wait_for_room_and_a_short_write_both_carry_the_whole_line` (a stand-in that refuses twice,
takes a few bytes at a time,
and is interrupted once),
and the seven error numbers above.
Proved to fail by planting the old behaviour back:
with the first refusal dropped the first two fail,
the first with `left: 65536` against `right: 65596` (the notice lost) and the second with the line arriving without its end;
with `writeln!` in place of the one write the line-end control fails with the line's bytes at the end of the pipe and no `10` after them;
with the bound at 6 s the third fails with `left: 6s` against `right: 1s`.
Left:
a stream that is blocking and full still holds the command until its reader reads,
which neither release changed;
the interleaving of a second writer between a notice and its line end is gone with the one write,
and no control holds it.

### L3: no test reached ten of the eleven writer sites

Changed:
one control reaches all of them and every future one:
`every_word_this_crate_says_leaves_through_this_module` walks the crate's own
`src` folder,
skips the test files,
and fails on any `print!`,
`println!`,
`eprint!` or
`eprintln!` outside a comment.
It reads the 248 `.rs` files under `src`,
skips the 66 whose names end in `_tests.rs`,
and found no site after the change above.
Proved to fail by putting one site back:
with `eprintln!` in `what_every_verb_prints.rs` again it fails with
`these do: <path>/what_every_verb_prints.rs:68: eprintln!`.
Left:
the control reads source,
so it holds that no macro call is there and not what a call would do;
the behaviour of the writer is held by the controls of L2.

### L4: the controls the earlier round added, and the edits that passed them

The read named four edits that stayed green under the three controls this record's earlier
section describes,
and one more that no control covered.
Each now has a control that goes red under it,
and each red was run:

  a deleted `left.sort()`:
the rebuild now reads the folder's entries through
`in_the_order_it_is_read`,
which a test build can set to name order or its reverse,
and `a_sync_names_each_kept_temporary_link_once_in_name_order_after_the_removals_it_made`
plants the reverse.
With the sort deleted it fails:
`the kept lines come in name order, whichever order the directory listed the names in`.
  a reserve narrowed to this machine's 70-byte suffix:
`the_reserve_is_the_widest_temporary_name_a_run_can_write` derives the widest
name from each field's type and from the kernel's own boot identifier.
With the reserve at 70 it fails with `left: 70` against `right: 95`.
  a name limit of 255 bytes written in place of `statvfs`:
`the_name_limit_comes_from_the_file_system_and_not_from_a_number_written_here`
plants 143 bytes (the limit `README.md` names for eCryptfs)
and refuses one byte past it.
With 255 written in place of the file system's answer it fails with
`one byte past the planted limit is refused`.
The plant had to move behind the question first:
its first shape answered before `statvfs` was asked,
  and the hard-coded 255 passed.
  a bound of 600 ms passed at `ProcessRunner::run`:
`the_shipped_runner_is_silent_for_a_program_that_answers_inside_the_bound`
starts the shipped runner on a fixture whose answer takes about a second,
and reads its standard error.
With `Duration::from_millis(600)` at that call it fails with
`an answer inside the bound prints no line about waiting: ... 0.6 s after this command started it`,
while `the_shipped_runner_names_a_program_whose_answer_passes_the_bound` stays
green,
which is the read's point.
  a `say` that panicked on every kind but `ENOSPC` and `EPIPE`:
the seven error numbers above.
  a failed rebuild that dropped the kept names it reached:
`a_run_that_fails_a_removal_still_names_the_temporary_link_it_kept` plants a kept
name and an orphan whose removal the kernel refuses,
with the folder in name order so the kept name is judged first.
With `report.exposure_links_left` emptied on the failure it fails with
`the run names the temporary link it kept although a later removal failed`.

Left:
the reverse-name-order plant is a test build's own reading of the folder,
so the shipped order is still the directory's;
no control holds a file system that lists names in another order.

### L5: the arrival stop ended 2, not 126 or 127

The earlier section's list said the five shadow lines end 126 or 127.
Measured on 2026-11-28T09:02:24-05:00 with the released `0.2.7-alpha.21`,
started under the name `mpm` by a parent that wrote the arrival marker for itself:

```text
status 2
stderr: monochromatic-mpm-shadow 0.2.7-alpha.21: stopped at once, before doing anything, because it was started by a shadow this control stood in for (process 821385) as the real `mpm`; a shadow never starts a shadow. ... Exit status 2 means this stop.
```

`ARRIVAL_EXIT_CODE` is 2 (`src/shadow_identity/arrival_marker.rs:27`).
Changed:
the record's sentence,
which now gives each of the five its own status.

### L6: `bin --json` does read the plan

The earlier section said `bin` and `prune --toolchain` never read the plan.
That is true of the reader that carries the check and false of `bin --json`,
which opens the plan through `read_plan`.
Measured on 2026-11-28T09:02:31-05:00 with the released `0.2.7-alpha.21`
under `strace --trace=openat`,
on the repository's own plan and lock,
counting the opens of `toolchain.plan.jsonc`:
`bin` opened it no time
(it opened the lock once),
`bin --json` opened it once,
and `install --lockfile-only --frozen-lockfile` opened it once and the lock twice,
which is the control that shows the tracer sees an open.
Changed:
the record's two sentences,
and one `README.md` sentence that now says the check is made where the plan is read
through the reader that carries it,
and that `bin --json` opens the plan through one without it.
The conclusion the earlier section drew holds:
a person whose plan declares such a bin can still print the exposure folder and the
IDE file.

### L7: a failing read stops the rebuild too

The earlier section's sentences said a removal that fails stops the rebuild's pass.
So does a failing read:
the pass ends at the directory's own entry,
the entry's metadata,
the link's target or the removal (`the_links_no_row_declares.rs`,
four `break`s).
Measured on 2026-11-28T09:03:01-05:00 with the released `0.2.7-alpha.21`,
with the orphan's `readlink` answering `EIO` by `strace` injection:

```text
status=1
toolchain install: 0 installed, 0 unchanged, 1 failed
toolchain install: exposure directory failed: cannot read the link <farm>/aaa-orphan: Input/output error (os error 5)
```

and both planted orphan links were still in the folder afterwards,
neither removed nor named,
which is what a pass that stopped shows.
Changed:
`README.md` and the module doc of that file now say "a failing read or removal".
Left:
the other two stops (the directory's entry and the entry's metadata) are read from
the source and not run;
the read measured only the link's target.

### L8: two pointers that led nowhere

The earlier section's `What stays open` held seven items
(the `###` headings from "A temporary link an earlier build wrote" to "The report on
standard output aborts when that stream refuses it"),
and none named the farm link's two kept states that the section on F-L5 pointed at,
nor were eleven notice sites "the other seven".
Changed:
an item,
"The farm link's two kept states no test holds",
is now in that list,
the F-L5 sentence points at it by name,
and the count is nine of eleven.
The report item itself is marked closed by M1 above rather than removed,
because the rounds after this one read what it measured.

### What this round did not run

- The alpha.21 read's own fixtures were not re-run:
  its six open items stayed open and recorded,
  and their states need a real second process namespace,
  a reboot,
  a deep checkout or two released binaries held at a call.
- `prune --toolchain` in the state where it deletes and then prints,
  and `update` and `outdated` behind a refused stream:
  the first needs a fixture with a version to delete and a `.git`,
  the other two need the network.
- A real `rustup`,
  `cargo binstall`,
  `pnpm add`,
  `uv tool install`,
  `go install` or `mpm`:
  every program this round started was a stand-in.
- A file system whose name limit is not 255 bytes:
  the control plants the answer instead,
  and says so.

## The alpha.22 read: the wait paid per write, the silence of a lost report, and eight Lows (read written 2026-11-28T17:56:39-05:00)

Status:
**unapproved and non-final**.
Written by the round that answered the read,
not by the read itself.
The read was a second pass by a session of the same vendor as this package's coordinating session,
so it is not an independent review.
Its report lived in a scratch folder that expires a day after its last change,
so every figure taken from it is restated here as a fact,
and what this round measured itself is below.

The read found no High,
two Medium and eight Low,
and it ran both released binaries.
This round reproduced each finding on the released `0.2.7-alpha.22` archive
(sha256 `fdda3f3015dc28860562cb4ce4e63396458e3364e6dcc4f94ad848896bcd49db`,
the value the read recorded),
with the read's own pipe harness for the stream states,
then ran the same arms against this branch's release build.
The raw lines are the run's `keep/reproduction-before-alpha-22.txt` and
`keep/reproduction-after-this-branch.txt`,
which expire with the run's folder;
the numbers below are what a later reader has.

### M1: the bound was paid once per write, so a stuck stream cost a second per line

Reproduced at 2026-11-28T18:42:17-05:00 on the released archive:
`prune` over fixtures whose stale crates make two report lines each,
standard output a non-blocking pipe filled to its capacity with nobody reading it,
each arm beside a file arm on the same fixture.

```text
lines=2  full pipe 2.067 s   file 0.001 s
lines=6  full pipe 6.123 s   file 0.004 s
```

That is about one second per line,
which the constant's own text denied:
"A reader that stops altogether costs the command this 1 s once for that stream and no more".
Changed:
`src/notices.rs` keeps one `TheBoundAStreamRanOut` for each real stream,
the write that runs out the bound remembers it on the stream that refused it,
and every later write to that stream makes one attempt and drops.
The same arms at 2026-11-28T18:42:29-05:00,
against this branch's build:

```text
lines=2  full pipe 1.065 s   file 0.001 s
lines=6  full pipe 1.066 s   file 0.001 s
```

Controls:
`a_stream_that_ran_out_the_bound_once_costs_the_bound_and_no_more` derives its expectation from the constant and the number of lines and never from a typed duration,
and it counts each later line's attempts,
so what it holds is one attempt per later line;
`a_stream_nobody_reads_costs_the_wait_once_however_many_lines_the_command_prints` runs the built binary over two lines and over six on a pipe nobody reads,
in two paired rounds,
and holds six lines under twice the two-line arm,
which no wait paid per line can be.
Proved to fail,
both:
with the notice path made to start a fresh clock per call the first fails after 4.06 s with "line 2 made 55 attempts",
and with `report_line` made to start one per call the second fails with "6 lines cost 6.088 s and 2 lines cost 2.030 s".
The two stream statics are what makes this hold across calls,
and the second control is what holds them:
a change that gave `report_line` its own clock again leaves every in-crate control green.

Left:
the bound is one wait for each stream,
so a command whose two streams both stop reading pays it twice and no more,
which `README.md` now says.

### M2: a report that did not arrive was silent on both streams, and `bin` exited 0 with nothing delivered

Reproduced at 2026-11-28T18:42:17-05:00 on the released archive,
standard error a file and standard output in each state:

```text
bin          devfull     exit=0  0 bytes delivered  stderr empty
bin --json   devfull     exit=0  0 bytes delivered  stderr empty
bin --json   closedpipe  exit=0  0 bytes delivered  stderr empty
bin --json   file        exit=0  76 bytes delivered
list         devfull     exit=1  0 bytes delivered  stderr empty
prune        devfull     exit=0  the stale crate was deleted, stderr empty
```

So a script that runs `bin --json > plan-paths.json` on a full disk read an empty plan as a success,
and `prune` deleted what it meant to delete while saying nothing about the report it lost.
The read's judgement of the rationale holds:
the reason the old section gave for the silence (that a caller cannot be told,
because the stream is the only place a program says so) is true only when the one stream both refuses and is the only channel.
It is not true when standard output refuses and standard error works.

The two changes below are picks of the coordinating session,
each with the veto open,
and the code shows neither to be wrong.
The way not taken for both is today's:
status 0 and silence,
which the read shows giving a script an empty file.

#### Pick 1: one line on standard error names a report that did not arrive
Built in `write_a_report` (`src/notices.rs`),
which both `report` and `report_line_on` reach.
The line names the report,
how many of its bytes the stream took,
and what the stream answered,
as this arm of the fixed build shows:

```text
bin --json  devfull  exit=1  stderr: mpm-shadow: the report on standard output did not reach it whole
                                  (0 of 76 bytes): the stream answered No space left on device (os error 28);
                                  what it had to say is lost
```

Its cost,
which the code shows:
one such line for each report the stream refuses,
so a command with many report lines against a stream that stopped reading says many lines on standard error.
Each of those costs one attempt and no wait,
because the memory of M1 covers the notice stream too,
and a notice's own loss is dropped in silence,
since the only channel left to it is the one that refused it.
Control:
`the_line_about_a_report_that_did_not_arrive_names_the_report_and_the_streams_answer` holds the line's three arms (refused,
cut at the bound,
took nothing),
and the binary-level arms of `tests/the_report_on_standard_output.rs` hold that the line reaches the real standard error.
Proved to fail:
with the say removed from `write_a_report` the binary-level `bin`,
`bin --json`,
`list`,
`prune` and `install` arms all fail on the missing line.

#### Pick 2: a verb whose only product is its text ends non-zero when that text is lost
`report` and `report_line` answer `TheReportReachedTheStream`,
and `the_status_when_the_report_is_the_only_product` turns a report that did not arrive into
`THE_REPORT_WAS_LOST_EXIT_CODE`.
The code decides which verbs are in the class:

- `bin`,
  `bin --json`,
  `list` and `outdated` print the whole of their result;
- `prune --toolchain --dry-run` deletes nothing,
  so its list is the whole of what it produced;
- `install`,
  `update`,
  `prune`,
  `prune --toolchain` and `verify-archive` changed something or answered with their status,
  and keep the status their work gave them.

`verify-archive` is the one worth arguing:
its text is a courtesy beside a verdict its exit status already carries,
so a caller that received no line still has the answer,
which is why it keeps the work's own status.
`outdated` is in the class for the opposite reason:
it writes nothing,
and its list is all a caller came for.
Control:
`tests/the_report_on_standard_output.rs` runs the built binary with `/dev/full` as standard output for `bin` and `bin --json` and holds the lost-report status,
and it holds `prune`'s 0 with the stale crate deleted in the same state.
Proved to fail:
with the loss answered as one that arrived,
the `bin` and `bin --json` arms fail on the status,
and `prune`,
`list` and `install` fail on the line.
The status chosen is 1,
which this program already uses for a failure,
rather than a code of its own:
`list` and `outdated` answer 1 for drift and movement anyway,
so a caller distinguishes a lost report from those by the line on standard error and not by the number.
`README.md` lists the new cause under 1.

### L1: "a line is never left without its end" was true only up to a pipe's atomic size

`README.md` said "A line and its line end are written in one piece",
and therefore that a notice or a report line is never left without its end.
The code comment was qualified ("on a stream that answers atomically");
the README was not,
and a pipe answers atomically only up to 4096 bytes.
Reproduced at 2026-11-28T18:42:17-05:00 on the released archive,
`install --frozen-lockfile <9000 bytes of x>` (a refusal of 9707 bytes) with standard error a non-blocking one-page pipe with one page free:
exit 2,
4096 bytes on the pipe,
no line end.
The fixed build answers the same way at 2026-11-28T18:42:29-05:00,
because no writer can make a write longer than that atomic size whole.
Changed:
the README section says what a line longer than the atomic size gets,
and that the stale line's loss is named on standard error while a notice's is not.
Left:
the cut itself;
the only cure would be a refusal to print a sentence longer than 4096 bytes,
which would lose the sentence whole instead of leaving it short.

### L2: no control held that `say_on` writes a line and its end as one write

`say_on` and `report_line_on` are two copies of one four-line body,
and only `report_line_on` had a line-end control.
Changed:
`a_notice_line_is_never_written_without_its_line_end` is the same two-arm control one byte apart for the notice path,
on a real one-page pipe of this crate's own.
Proved to fail:
with `say_on` writing the line and then its end,
the arm with room for the line alone takes the line and drops its end,
and the control fails with "with room for the line alone,
neither the line nor its end went in".

### L3: nothing held the pause, so a retry that spins would have stayed green

The bound's own control read the wall time a call took,
which a spinning retry takes exactly as long to reach.
Changed:
`a_wait_for_room_makes_few_attempts_because_it_pauses` counts the attempts one wait makes against a
stand-in that answers "not now" to everything,
with a ceiling derived from the bound and the longest pause between two attempts (200 here),
and the count needs no clock reading at all.
With the pause in place one wait makes about 55 attempts.
Proved to fail:
with `std::thread::sleep(pause)` deleted the same wait makes 51470024 attempts in the bound.

### L4: no control ran the standard-output handles, and the scan that guards "every word" saw four macros

Three gaps,
each answered:

- `report` and `report_line` were called by no control,
so a change that made them write to standard error,
  or `.expect()` their write,
  stayed green.
  Changed:
  `tests/the_report_on_standard_output.rs` runs the built binary in seven arms and reads its real two streams:
  `bin` and `bin --json` on `/dev/full` and on a file,
  `list` on `/dev/full`,
  `prune` on `/dev/full` with the stale crate checked afterwards,
  `install --frozen-lockfile go:example.com/cmd/fixgo@v1.0.0` on `/dev/full` with the plan entry and the check's own refusal read,
  and the pipe arm of M1.
  The file arm is what holds the stream:
  a change that made the report go to standard error leaves it empty.
  Proved to fail:
  with the loss answered as one that arrived,
  five of the six arms that run without the pipe arm fail.
- The read's second point is that `std::io::stdout().write_all(..).expect(..)` answers the macro scan.
  Changed:
  the scan now also fails on a source file other than `notices.rs` that names `stdout()` or `stderr()`.
  Proved to fail:
  with that writer planted in `print_line`,
  `every_word_this_crate_says_leaves_through_this_module` fails with
  `what_every_verb_prints.rs:49: stdout()`.
- The claim "`install` reaches its sync" had no behavioural control.
Changed:
  the install arm above reproduces the read's own case at the boundary:
  the plan entry is written,
  the lock check's disagreement is the command's status of 1 and is on standard error,
  and the two refused report lines are named beside it.
  It is the read's first claim,
  held.

Left:
the scan still reads each line up to its first `//`,
so a line whose string literal holds `//` before a call hides that call.
The read found no instance;
the control's own doc now states it,
and the binary-level arms do not depend on the scan.

### L5: the name-limit control stayed green when a number replaced the file system's answer

`the_longest_name_the_folder_holds` read its limit as
`a_planted_name_limit().unwrap_or(facts.f_namemax)`,
so `unwrap_or(255)` replaced the file system's answer and every control stayed green,
on a machine whose file systems all answer 255.
Changed:
the question is put to `the_facts_the_file_system_gives`,
which answers the kernel's facts or a control's plant of them,
and the one read of `longest_name` has no fallback beside it.
The control now plants two limits,
eCryptfs's 143 bytes and this machine's own answer plus one (256 here),
so a 255 written where the answer is read fails the second arm,
and a third plant of zero holds that a file system answering no names refuses nothing
rather than refusing every bin against zero.
Proved to fail:
with 255 written in place of the facts' answer the 143-byte arm accepts a bin one byte past its limit,
and the control fails on the refused arm it expects.

### L6: clap's text is not retried, and "in the same way" read as if it were

The read measured `--version` and `--help` delivering nothing on a full non-blocking pipe in 0.001 s,
where this crate's own words arrive once the reader drains.
This round's arms agree:
at 2026-11-28T18:42:29-05:00,
standard output a non-blocking pipe filled to capacity whose reader drains after 300 ms,
`--version` and `--help` delivered no byte and ended 0 in 0.001 s each,
while `prune`'s own two lines arrived whole (522 bytes) in 0.314 s.
Changed:
`README.md` now says clap's writer makes no wait at all,
drops a refused answer at once,
and writes its text in several pieces,
so a piece of it can be cut while the rest is dropped.
Left:
clap's writer is not this module's,
and no control here holds what it does with a refusing stream beyond the arms above.

### L7: a measurement sentence could not be recomputed from its own numbers

The constant's doc and the alpha.21 section above said the bound is "about forty times the control arm's own spread (its slowest sample was 1.6 times its median)",
from a control median of 0.024 ms and a slowest sample of 0.037 ms.
1 s over their 0.013 ms difference is about seventy-seven thousand,
and 0.037 over 0.024 is about one and a half,
so neither figure followed from the numbers beside it.
Changed:
both sentences now give each division with its operands:
about twelve thousand times the slowest wait measured (1 s over 0.082 ms),
about forty-two thousand times the control arm's median (1 s over 0.024 ms),
and about seventy-seven thousand times the 0.013 ms between that median and its slowest sample.
The bound itself is unchanged.

### L8: two comments said reverse order where the code plants name order

`a_run_that_fails_a_removal_still_names_the_temporary_link_it_kept` said the folder was given the reverse
of name order and that the kept name's first letter kept it ahead of the orphans.
The test plants `TheFoldersOrder::NameOrder`,
the code sorts the three names,
and what puts the kept name first is the leading dot a temporary link's name always begins with.
Changed:
both comments now say name order and the leading dot.
No control could hold a comment,
and the test's arms are unchanged.

### What this round did not run

- `update` and `outdated` behind a refusing stream:
  both need the network,
  and the rule they share with `list` is held there.
- `prune --toolchain`,
  with and without `--dry-run`,
  in the state where it deletes and then prints:
  it needs a fixture holding a cargo tool version no lock names,
  and a `.git`.
  The round after this one built that fixture and both arms,
  under its own M1 and L2.
- `verify-archive` behind a refusing stream:
  it needs a fixture archive whose SHA-256 the lock records.
- A real `rustup`,
  `cargo binstall`,
  `pnpm`,
  `uv`,
  `go` or `mpm`:
  every program the arms started was this crate's own binary.
- A file system whose name limit is not 255 bytes:
  the control plants the answer and says so.
- A real eCryptfs mount,
  and anything on another platform.

### What stays open after the alpha.22 read

- The source scan reads each line up to its first `//`,
  so a call hidden behind a `//` inside a string literal is not found.
- A blocking stream whose reader stopped still holds the command until that reader reads.
Neither release changed that,
  and no bound covers it.
- A line longer than a pipe's atomic size can still be cut on a non-blocking pipe,
  which `README.md` now says instead of denying.
- clap's own text is neither retried nor written in one piece,
  and no control of this crate covers its writer.

## The alpha.23 read: a finished build kept for a marker alone, and eight Lows (read written 2026-11-28T20:46:59-05:00)

First shipped:
`0.2.7-alpha.26`,
whose release commit `ea62e3434a` is the first to carry this round
(the merge is an ancestor of it and no ancestor of `0.2.7-alpha.25`'s `a2c2c974eb`).

Status:
**unapproved and non-final**.
Written by the round that answered the read,
not by the read itself.
The read was a second pass by a session of the same vendor as this package's coordinating session,
so it is not an independent review.
Its report and the throwaway worlds,
stand-ins and pipe harnesses it used lived in a scratch folder that expires a day after its last change,
so every figure taken from it is restated here as a fact,
and what this round measured itself is below.
The owner declares completion.

The read found one High,
three Medium and eight Low.
This round reproduced the state of each finding where a control can reach it,
against this branch's build,
and took the fix out again for the red each control had to show;
it did not run the released `0.2.7-alpha.23` archive,
so a red below is this branch's code with that one change removed,
never the release's binary.
Every run used throwaway `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR` where a program was started by hand,
and the crate's own test rigs stand in for `cargo`,
`pnpm`,
`uv` and `rustup`;
no real package manager and no network was used.
The raw lines are the run's `keep/logs/`,
which expire with the run's folder.

### H1: a finished build was replaced only for its marker, and the install reported success

Confirmed by reading and by the state the read planted:
`publish_the_finished_build` passed an empty program name to `publish_staged`,
which asks `is_finished` for the marker alone when that name is empty,
while `list` asked for the marker and every declared program.
A version directory that carried the marker and lost a program therefore read drift for ever while every install
built the tool,
threw the build away as already there,
and ended 0.

Fixed:
`publish_staged` and its three helpers take the programs the copy at the version's name must still hold,
and answer with `is_finished_holding` (marker plus each of them,
an empty slice for the marker alone).
The archive route passes the one program that finishes its install and the Git route every program its plan declares,
which is the same question `list` asks.
A copy that fails it is replaced through the exchange the archive route already had.

Control:
`a_marked_copy_that_lost_a_declared_program_is_replaced_by_the_fresh_build` plants a finished install,
deletes the declared program,
and holds that one sync builds the version again,
puts the program back,
links it in the exposure folder,
and leaves `list` reading the tool as installed.
Red with only the `publish_staged` argument reverted:
`the fresh build replaced the copy that lost its program instead of being dropped as already there`.
`two_installs_in_a_row_leave_list_reading_ok` is the positive control:
the second sync starts no build and counts the tool unchanged.

### M1: `prune --toolchain --dry-run` followed its last line's fate

Confirmed by reading `the_prune_command.rs`,
which overwrote one answer per line,
and the same shape was in `prune --managers`,
whose loops did the same.

Fixed:
`TheReportReachedTheStream::and_the_line_after` states the rule once,
and both verbs accumulate through it.

Control:
`a_toolchain_prune_dry_run_whose_first_line_was_lost_ends_non_zero` runs the built binary over a fixture with two
version directories no lock names and a repository `git init`,
with standard output a non-blocking pipe whose room is taken from the command's own two lines:
the first line is refused and the last delivered.
The red was exit 0,
with `the report line on standard output did not reach it whole (0 of 151 bytes)` on standard error.
`a_toolchain_prune_dry_run_ends_on_the_fate_of_every_line` holds both ends:
room for every line ends 0 with every line delivered,
and room for none ends non-zero.

The pipe is filled to `capacity - room` and not by draining a full pipe:
measured 2026-11-28T20:52:20-05:00 on this machine's 64 KiB pipe,
a hole of 275 bytes made by draining a full pipe refused a 257-byte write,
while the same 275 bytes left by filling to `capacity - room` took it.

### M2: an earlier release's finished Git build was rebuilt once, and only once an install could succeed

Confirmed by reading and by the state the read planted:
`cargo install --root` writes cargo's own record and every program it placed,
and this release's marker was absent,
so `list` read the tool as absent and the first install after upgrading rebuilt it from source.

Cargo's source at the installed cargo's commit `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`
(`cargo 1.102.0-nightly`,
fetched for this round) says the record cannot arrive before the programs:

- `src/ops/cargo_install.rs` copies the binaries into a staging directory under the root (`:490` to `:502`),
  renames them into `bin` (`:512` to `:538`),
  and calls `tracker.save()` after all of them (`:570`).
- `src/ops/common_for_install_and_uninstall.rs` writes `.crates.toml` and then `.crates2.json` in `save`
  (`:289` to `:306`),
  and creates both files empty when it loads the tracker at the start of an install (`:103` to `:107`).

So a populated record naming the crate beside every declared program is a finished build,
and a killed build leaves an empty record:
`a_cargo_record_says_the_build_finished` asks exactly that,
and `install_cargo_git` adopts such a directory by writing the marker and building nothing.

Controls,
red with the adoption switched off (`the finished build was adopted instead of being built again`,
left 1,
right 0):

- `an_earlier_releases_finished_build_is_adopted_without_a_build`:
  no build line,
  the marker written,
  `list` reads the tool installed,
  and a second sync counts it unchanged.
- `a_killed_builds_empty_record_beside_its_programs_is_built_again` holds what a kill leaves.
- `a_record_beside_a_lost_program_is_not_adopted` holds that the rebuild still happens for a lost program.

The stand-ins now record every program they place,
which is what cargo's `mark_installed` does.

### M3: a declared program an installed archive tool lost read `ok`

Confirmed by reading and by the read's own run on a `cargo-binstall` tool.
Every archive install now writes `.mpm-shadow-programs` beside the completion marker,
naming the declared programs the copy held when the install finished,
and three questions read it:
the third-party archive observer,
the newest finished copy of a release archive of this repository,
and the publish itself,
which asks the copy at the version's name for exactly what the fresh copy holds.

Fixed for the archive routes:
`a_declared_program_the_archive_placed_and_a_later_change_removed_reads_drift_and_one_install_puts_it_back`
installs a two-program archive over the fake network,
deletes one program,
and holds that `list` reads drift and one install puts it back.
Red with only the record check removed:
`a program the record names and the copy lost is drift, not a tool that is in sync`,
left `Some("0.2.1")`,
right `None`;
`the_newest_finished_archive_is_one_that_holds_every_program_its_record_names` was red in the same run
(left `Some("0.2.1")`,
right `Some("0.2.0")`).
`a_declared_program_the_archive_never_held_is_not_drift` and
`a_copy_with_no_record_is_read_as_the_directory_alone_was` are the two controls the rule needs.

Not changed,
with why:
`cargo-binstall` and the registry route,
because cargo calls a copy fresh while the binaries it records exist
(`check_upgrade` and `find_duplicates` in `common_for_install_and_uninstall.rs` of that commit),
so an install would not put a partly lost crate back and making it drift would be a failure no install repairs;
`pnpm`,
`uv` and `bin-sourced`,
whose observers read a listing of packages and keep no record of the programs an install placed;
`rustup-toolchain`,
whose row is judged by `rustup`'s account of its components and targets.
`go-install` and `android-sdk` already ask every declared program.

### L1: the sentence said "none" where the code asks for every program

Fixed:
the failure now says the build `does not hold every executable the plan declares`,
the README bullet says the same,
and the control is named `a_build_that_does_not_hold_every_declared_bin_is_no_install`.
The build the read planted (a plan naming two programs,
a build placing one) now fails with words that match it.

### L2: controls the release's claims lean on

Added,
each shown red:

- `a_list_report_a_refused_standard_output_did_not_take_ends_non_zero_when_every_tool_is_in_sync`:
  the old `list` arm ran over a drifting fixture,
  so it ended 1 either way.
  Here both tools are planted where their observers look,
  the whole run ends 0,
  and only the refused stream makes it end non-zero.
  Red with the lost-report status made the work's own:
  `Some(0)`,
  expected `Some(1)`.
- `a_record_two_files_a_kill_emptied_are_not_an_installed_tool`:
  the zero-byte `.crates.toml` and `.crates2.json` raise six hundred eighty-two's comment describes are now planted,
  and the next run retries the install.
  Its positive arm is the existing `a_cargo_binstall_tool_is_read_from_its_version_directory_without_starting_a_program`,
  which reads a populated record as installed,
  so the control tells the two apart.
- the two builds that must clean up:
  `a_failed_build_from_a_git_source_leaves_nothing_at_the_versions_name` and
  `a_build_that_does_not_hold_every_declared_bin_is_no_install` now also hold that the hidden directory is gone.
  Red with `discard_path(&staging)` removed from both arms.
- `a_version_directory_with_the_programs_and_no_marker_is_absent` had no recorded red;
  red with the marker check taken out of `the_build_is_finished`:
  `a version directory an earlier release left carries no marker, so the next install builds it once more`,
  left `Some("1.2.3")`,
  right `None`.

Not added,
with why:
no arm runs `outdated` with a refused report,
because the verb needs a registry answer and the binary's own HTTP client is what runs in `tests/`;
that this machine's firewall refuses a freshly built program's connections is recorded in the rules file and is the
reason.
The shared rule that verb uses is held by the `bin` and `list` arms.

### L3: a closed standard output

Not a defect in this crate,
and the promise is corrected.
The Rust runtime opens `/dev/null` on a closed standard descriptor before the program's first line
(`library/std/src/sys/pal/unix/mod.rs` of the toolchain this crate is built with:
`sanitize_standard_fds`,
which opens `/dev/null` with `O_RDWR` at `:66` and is called at `:26`),
so `mpm-shadow bin >&-` writes into `/dev/null` and the writer sees a stream that took every byte.
Telling that apart from `> /dev/null` would need the descriptor's open flags,
and a real redirect made with `<>` would then be refused;
a false failure on a stream a caller meant to discard is worse than a lost report nobody asked to read.
The README's section on a refused stream now says so,
and `notices.rs`'s comment about a closed descriptor is corrected with it.

### L4: the memory of the bound never cleared

Fixed:
the memory clears on every write that takes bytes,
so a reader that drains and stalls again is waited for again,
while a reader that never takes another byte still costs one wait.
A write that finds the bound already spent says so with its own reason instead of naming a wait it did not make.

Controls:
`a_reader_that_drains_and_then_stops_again_is_waited_for_again` drives one stand-in stream through stop,
drain,
stop and drain,
and needs no clock:
red before the fix,
`the line after a drain is waited for again,
and it made 1 attempts`.
`a_write_after_the_bound_was_spent_says_it_made_one_attempt` holds the new reason and its words.
`a_stream_that_ran_out_the_bound_once_costs_the_bound_and_no_more` still holds the one-wait bound for a reader that
never comes back.
The read's end-to-end pipe harness was not rebuilt;
the flag lives in the writer,
which is where the control is.

### L5: a dead installer's hidden Git directory

Nothing in this crate removes it but `prune --toolchain`.
The recursive sweep before a sync runs for the archive route only
(`the_sync_itself.rs`,
the `Route::Archive` test),
the daily update runs `toolchain:update` and `toolchain:install` and no `prune`
(`daily-update-plan.ts`),
and the README says `prune --toolchain` is what removes it.
What should remove it:
the same pass that sweeps the archive route's leftovers,
or the daily update running `prune --toolchain` itself.
Both change when a directory is deleted,
and neither is decided by a record this package has,
so nothing was built.

Fixed,
the sentence:
`WHAT_A_LATER_INSTALL_DOES_WITH_A_FINISHED_BUILD` now says what this route does,
`no install publishes or removes that directory, prune --toolchain removes it once the process that made it has
ended, and that prune names the one it cannot judge and leaves it`,
where it had carried over the archive route's words about an install in another process namespace.

### L6: two documents

Rendered and corrected:
the "Exit codes" entry `1` got back the indentation of its first line and the long line about a recovery was
broken at a semantic boundary;
the section below was added with the same care.
Both files were rendered with `pandoc --from=gfm --to=html5` and read.

### L7: `android-sdk` reads programs, not packages, and a re-run is not atomic

Not changed,
and named in the README:
the observer asks every declared program,
which is right for the shipped plan (all seventeen exist in an SDK whose package step finished),
and it cannot see `platforms/android-*` or the NDK,
which no declared program names.
The re-run it does on drift is `remove_dir_all` and a rename,
so the programs a person uses are gone for that window.
Closing the first needs a record of the packages an install placed,
which the plan does not name and no record here holds;
closing the second needs the exchange a rename cannot do for two directories one inside the other.

### L8: the split of unresolved bins, and two labels

Fixed:
`SyncReport` now carries `install_failed`,
the tools whose own install did not finish,
so a tool that installed and then failed its postinstall step is no longer told `this run's install of it did
not finish`;
the two membership tests in `the_bins_that_did_not_resolve.rs` read that list;
the comments at the sync and in that module say what the step does (it adds one sentence and moves a name between
two lines) rather than that it counts a tool as failed;
and the program names in the sentence are quoted,
so `the bin below` no longer reads as the word "below".
The README examples carry the quotes.

### What this round did not run

- The released `0.2.7-alpha.23` archive:
  every red is this branch's code with one change taken out,
  and every green is this branch's build.
- A real `cargo`,
  `cargo binstall`,
  `pnpm`,
  `uv`,
  `rustup`,
  `go`,
  `bin`,
  `android` or `mpm`.
- `outdated` with a refused report,
  for the reason under L2.
- The aarch64 archive and anything on macOS or Windows.
- A file system that cannot exchange two names,
  a mount with `hidepid`,
  another process namespace,
  and a reboot between a kill and a prune.

## The alpha.24 read: a moved row lost its working install, and eight other findings this round closed or answered (read written 2026-11-28T22:11:48-05:00)

First shipped:
`0.2.7-alpha.26`,
whose release commit `ea62e3434a` is the first to carry this round
(the merge is an ancestor of it and no ancestor of `0.2.7-alpha.25`'s `a2c2c974eb`).

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.24` (release commit `6ca8b50368`),
ran the released binary on stand-ins for `pnpm`,
`uv`,
`rustup`,
the `bin` CLI and `cargo`,
and named two Highs,
nine Mediums and eight Lows.
It was another agent of the same vendor as the coordinating session,
so a second pass and not an independent review.
Its report and transcripts are scratch and expire a day after their last change,
so what this round leaned on from them is restated here,
and every red and green below is this round's own:
a fixture of throwaway home,
`XDG_*`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
stand-ins only,
one process per run in its own capped scope,
and no real package manager,
network or toolchain folder.

Between the read and this round,
`3a3e868740` (issue 6698,
released as `0.2.7-alpha.25`) closed part of what the read found,
and this round's binary is `0.2.7-alpha.25` plus the changes below.

### What `3a3e868740` had already closed

- A rustup row whose channel the daily update moved no longer counts as a row that left.
  Its install stays and the entry follows the row,
  so a refused channel leaves the working toolchain in place.
  Run:
  the lock moved from `nightly-2026-11-27` to `nightly-2026-11-28` with the stand-in refusing that
  toolchain's install,
  and the same with the toolchain installing and `rustup component add rustc-dev` refused.
  Both runs end 1 with
  `left the rustup toolchain nightly-2026-11-27 alone: this run's install of its row failed`.
- Two checkouts no longer judge one another's installs alone:
  a worktree that drops a row keeps the install while the checkout's lock still names it.
  Run with a `bin` row in a real `git worktree`.
- `prune --managers` takes `--lock` and reads it,
  so L2 of the read is closed:
  a clone's lock named with `--lock` keeps the install.
- A row that still asks for the same install is not removed by a failed install,
  and a known lock that cannot be read keeps every install.

What it left open,
and what this round did with it,
is in the findings below.

### H1: a moved row with a failed new install lost its working install

What stood:
a row that moved to **another route** (a uv row that became a pnpm row) lost the install it had
when the new install was refused,
with the false sentence
`removed the uv tool bar 2.0.0 (it was installed for the row bar, which no row of the lock declares any more)`.
The read's own rule is the fix:
an entry whose row still exists under the same id is not removed unless that row's new install succeeded,
and `prune --managers` gets the same protection or refuses such an entry.

Closed,
in this round:
an install a row replaces is kept under the record's `superseded` list,
so a later run still knows the tool made it;
the plan removes such an entry only when this run's install of the row succeeded,
which is the failure list an install run passes;
and `prune --managers`,
which installs nothing,
passes no list and refuses such an entry,
naming the install the row asks for now and that only an `install` replaces it.
Run:
the same uv-to-pnpm move with `pnpm add` refused keeps `bar 2.0.0` under uv,
ends 1,
and prints
`left the uv tool bar 2.0.0 alone: this run's install of its row failed, so what is there is not removed this time`.
Controls:
`a_row_that_moved_and_whose_new_install_failed_keeps_the_install_it_had`,
`prune_leaves_a_row_that_now_asks_for_another_install_to_install`,
`a_row_that_moved_to_another_route_loses_the_old_install_once_the_new_one_is_made`,
and `a_row_moved_to_another_route_whose_install_fails_keeps_the_install_it_had` through the built binary.

### H2: shared account installs were judged by one scope's lock

What the merge closed:
two checkouts.
What still stood:
the machine-wide scope.
A checkout that dropped a row removed the pnpm package and the uv tool that the machine-wide plan still
declared,
and the machine-wide `list` then read both as absent.

The crate's records decided nothing about how one scope learns of the other's lock.
The ways,
and what this round chose:

- a fixed path both sides already agree on:
  the machine-wide lock is `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/toolchain.lock.json`,
  which a repository scope can name without storing anything.
  **Built**:
  a scope carries the other scope's lock path,
  a repository scope reads it as a known lock,
  and the machine-wide scope reads its own and the ones `--lock` names.
  Run:
  the machine-wide plan keeps both rows,
  the checkout drops them,
  and the checkout's run prints
  `left the pnpm package foo 1.0.0 alone: the lock /…/xdgc/monochromatic-dev/toolchain/toolchain.lock.json still names it`,
  leaving both installs and the machine-wide `list` in sync.
  Control:
  `a_machine_wide_lock_names_an_install_a_checkout_dropped`.
- a registry of checkouts written by every repository scope,
  which is how the machine-wide scope could learn the other direction.
  Not built:
  it stores new state that can go stale,
  and a person can do the same today with `prune --managers --lock <that checkout's lock>`.
- refusing every machine-wide retirement whose install a repository scope might share.
  Not built:
  it stops the machine-wide scope from ever converging,
  and it cannot tell a shared install from one only it wants.
- reading the account's manager listings for an install's requester.
  Not built:
  a listing names a package and a version and never the lock that asked for it.

What a person can do today:
`mpm-shadow prune --managers --lock <path>` reads any lock,
and `list --global` names what the machine-wide plan still declares.

### M1: `bin remove` resolved its name through the exposure folder

`bin`'s own source says how:
`getBinPath` (`cmd/root.go:134-157` of `marcosnils/bin` `v0.30.0`,
the version `toolchain.lock.json` pins) calls `exec.LookPath(name)`,
then requires the answer to be the path its configuration holds
(`os.ExpandEnv(bin.Path) == f`),
and refuses with `binary path <found> not found` otherwise;
a bare name is searched for in `PATH`,
and a name with a slash is looked up as that path.
The child's `PATH` starts with the scope's exposure folder,
where the link still stands while the retirement runs,
so the first attempt of every `bin` retirement was refused.
Closed:
each program is named by the full path of the file `bin` installed,
which is the configuration's own spelling,
and one call takes every program the row declared.
Run:
one `prune --managers` removes `rg` and empties the record;
before the fix it needed two runs.
Controls:
`each_route_is_removed_with_its_own_managers_command`,
`a_bin_removal_names_each_program_the_row_declared`.
The stand-in's `remove` was made to resolve a name the way `getBinPath` does before the fix was written,
and this round's stand-in says it is a stand-in where it is defined.

### M2: a moved row whose new install succeeded left the old install behind

Closed by the same `superseded` list:
the install the row replaced is recorded,
judged,
and removed once the new install succeeded.
Run:
the uv-to-pnpm move with pnpm installing prints
`removed the uv tool bar 2.0.0 (it was installed for the row bar, which now asks for the mpm-pnpm package 2.0.0; this run installed that one first)`.
A rustup channel move is the merge's own rule:
the row still installs a toolchain through rustup,
the entry follows the channel,
and the earlier toolchain stays with a line saying whether `cargo-shadow lean` retires it or a person runs
`rustup toolchain uninstall`.

### M3: an install a worktree made was never retired by the checkout

Closed for a worktree that still exists:
a full `install` and a `list` read the record of every worktree `git worktree list` reports,
judge its entries by the same known locks,
and write a removal back to the file the entry lives in.
Run:
a worktree installs `foo`,
the checkout drops the row and keeps nothing,
the worktree drops it too,
and the checkout's next install removes `foo` and empties the worktree's record.
Control:
`an_install_a_worktree_recorded_is_removed_once_no_lock_names_it`.
What this does not reach:
a worktree that is gone takes its record with it,
so an install only that record named cannot be named again;
the program is then on `PATH` with no record,
and the line about a program no record names says so.
The same change keeps a copied record's entries instead of erasing them.

### M4: a listing the tool could not read read as "absent"

Closed:
pnpm exiting 0 with output that is not JSON is a question that could not be asked;
a `uv tool list` or `bin list` that prints no row for the tool after a warning on standard error is one too;
and a rustup row is asked through `rustup toolchain list`,
because `rustup which --toolchain <channel> rustc` exits 1 both for a channel that is not installed and for
settings rustup cannot read.
Runs:
pnpm's banner on standard output,
a rustup that cannot read its settings,
and a uv that warns that a tool's receipt is broken.
Each keeps the entry and names the question:
`left the pnpm package foo 1.0.0 alone: pnpm could not be asked what it lists (…)`.
Controls:
`a_pnpm_listing_that_is_not_json_is_a_question_that_could_not_be_asked`,
`a_uv_listing_that_warns_about_a_broken_tool_is_a_question_that_could_not_be_asked`,
`a_rustup_channel_answers_through_the_toolchain_listing`.
What that keeps open:
the uv warning's shape is the read's citation of `crates/uv-tool-commands/src/list.rs`,
not a run of real uv;
only a line that is a warning counts,
so an ordinary message on standard error is no sign of a missing row.

### M5: a half-removed multi-program `bin` row was forgotten

Closed:
one `bin remove <path> <path>` call takes every program the row declared,
the read-back asks about all of them,
and the entry is gone only when none is listed.
The failure sentence also names the request that failed rather than the row's first.
Run:
one program's removal refused leaves `two` installed,
the run ends 1,
the entry stays,
and the next run removes the row whole.
Controls:
`a_half_removed_bin_row_whose_second_program_is_still_listed_keeps_its_entry`,
`a_bin_removal_names_each_program_the_row_declared`.

### M6: an unparsable record failed every `install` and `list` stayed green

Fixed as the read asks:
the message names the file and both ways out
(`restore it from a copy`,
or `delete it and run install again`),
and `list` and `prune --managers` refuse it too instead of reading it as empty.
Run:
a truncated record and a zero-byte one,
each failing `install`,
`list` and `prune --managers --dry-run` non-zero with the same sentence.
Control:
`a_record_this_release_cannot_read_is_refused_with_both_ways_out`.
Still true:
the run stops until a person acts,
because reading a damaged record as empty would make every recorded install invisible.

### M7: the version check accepted a prefix

Closed:
for a pnpm package,
a uv tool and a `bin` program the version is the install's identity,
so only an equal version is this tool's;
the host-suffix rule stays for a rustup channel.
Run:
a person's `foo@1.0.0-beta.1` over the recorded `1.0.0` stays and is named.
Control:
`a_pre_release_of_the_recorded_version_stays`.

### M8: a hand install at the recorded version after the record leaves with the row

Answered,
not changed:
no record of a name and a version can tell a person's install at that version from this tool's,
and an install identity would need a receipt the managers do not all give.
The README's sentence
`Nothing this tool did not install itself is touched`
was stronger than the design and now says what holds:
a person's install at another version,
or one made before the record named it,
is left and named,
and this one is not.
Run:
the read's own scenario,
unchanged.

### M9: the controls the read listed as missing

Each is now a control,
and each was shown red by planting the old behaviour back:

- a row that moves its route,
  its package or its rustup channel;
- `prune --managers` between a lock move and an install;
- a uv,
  rustup and `bin` refusal or changed version;
- an exit-0 listing this release cannot read,
  for pnpm,
  uv and `bin`;
- a `bin` row that fails half way;
- a real name resolution for `bin`;
- two scopes and two worktrees:
  a machine-wide lock,
  a worktree's record,
  and the same checkout through a
  symbolic link;
- `version_matches`'s leniency;
- a record write that fails after a removal;
- a recorded name that starts with `-`;
- what `list` counts.

Red:
the fixes were planted back by hand,
one small edit each,
and 11 of the controls failed:
`a_bin_removal_names_each_program_the_row_declared`,
`a_forgotten_rustup_entry_names_its_channel_once`,
`a_half_removed_bin_row_whose_second_program_is_still_listed_keeps_its_entry`,
`a_machine_wide_lock_names_an_install_a_checkout_dropped`,
`a_pnpm_listing_that_is_not_json_is_a_question_that_could_not_be_asked`,
`a_pre_release_of_the_recorded_version_stays`,
`a_row_that_moved_and_whose_new_install_failed_keeps_the_install_it_had`,
`a_rustup_channel_answers_through_the_toolchain_listing`,
`a_rustup_toolchain_that_is_not_a_dated_nightly_is_removed_by_this_tool`,
`each_route_is_removed_with_its_own_managers_command`,
`the_same_checkout_through_a_symbolic_link_is_one_scope`.
Green with the fixes in place:
67 of 67 in the same filter.
The read's remark that the failed-row control could not go red for its claim is answered by the two controls
above it:
one plants a row whose lock still asks for the same install,
the other a record whose row moved its route.

### L1 to L8

- L1,
  closed:
  a recorded package or program that starts with `-` names no install,
  so it never reaches a manager's command line.
  The `--` the read suggested was not added:
  each manager's own argument grammar would have to be run to prove it,
  and this round may not run one.
  Control:
  `an_entry_whose_package_or_program_starts_with_a_dash_names_no_install`.
- L2,
  closed by `3a3e868740`:
  `prune --managers --lock` reads the file it is given.
- L3,
  closed:
  a record that cannot be written after a removal is reported beside the removals.
  Control:
  `a_removal_whose_record_cannot_be_written_names_both_the_removal_and_the_failure`,
  and the run at the user boundary.
- L4,
  closed:
  a scope's identity is its root with every symbolic link resolved,
  so the same checkout through a link is one scope and its entries are not erased.
  A scope whose folder is gone is judged by the known locks.
  Control:
  `the_same_checkout_through_a_symbolic_link_is_one_scope`.
- L5,
  closed:
  one spelling of a thing and its version,
  so a rustup sentence names its channel once;
  a line about an install another run made names that possibility;
  a program in uv's link folder is not called one uv placed there;
  and the removed sentence for a replaced install has its own words.
  Controls:
  `a_forgotten_rustup_entry_names_its_channel_once`,
  `a_program_in_uvs_link_folder_is_not_called_one_uv_placed`.
- L6,
  answered:
  `pnpm remove --global <package>` removes the whole group a person bundled it into,
  and the README now says so.
  Not changed:
  telling a person's bundle from this tool's install would need the group's identity,
  which pnpm's listing holds only as the packages.
- L7,
  answered,
  not closed:
  one record file's read and write take no lock,
  so two runs of one scope at the same moment can lose or bring back an entry.
  Both are the safe direction:
  a forgotten or a stale entry,
  never a removal a lock names.
  Closing it needs one file per install,
  so a writer touches only its own,
  or an exclusive lock held across the read and the write.
  The README says so.
- L8,
  closed:
  `list` counts only the installs `install` would remove,
  prints the lines for what it leaves without a `leftover` prefix and without counting them,
  and a program no record names is drift.
  Run:
  the changed-version case prints its line and says `4 tools in sync`,
  and the unrecorded program ends `list` 1.
  Control:
  `list_counts_only_the_installs_install_would_remove`.

### What this round's own runs found that the controls had not

- `prune --managers` renewed the record to the version a row now names,
  though it installs nothing:
  the record would have named an install nothing made.
  A prune now keeps the version the manager holds and says which version the row asks for.
  Control:
  `prune_names_the_version_a_row_asks_for_without_renewing_the_record`.
- a listing whose standard error held anything at all was read as unaskable,
  including uv's ordinary answer for an empty list:
  only a warning counts now.
- `list`'s summary said `but  are still installed` when the only line it added was one about an install it
  leaves:
  with no count to name,
  the report's own summary stands.

### What this round did not run

- The released `0.2.7-alpha.24` archive:
  every red is this branch's build with one change planted back,
  and every green is this branch's build.
- A real `pnpm`,
  `uv`,
  `rustup`,
  `bin` or `cargo`,
  and no network but the fetch of `bin`'s source at `v0.30.0`.
- The daily update itself:
  what it does with a failing hard step is the read's inference from
  `daily-update-plan.ts` and this round did not re-read it.
- pnpm's install-group behaviour (L6) and the record write's race (L7):
  read,
  not run.
- Windows and macOS.

## The alpha.25 read: a night that installed everything does not fail on a lock it could not read, and seven findings this round closed or answered (read written 2026-11-29T04:20:00+00:00)

First shipped:
`0.2.7-alpha.26`,
whose release commit `ea62e3434a` is the first to carry this round
(the merge is an ancestor of it and no ancestor of `0.2.7-alpha.25`'s `a2c2c974eb`).

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.25` (release commit `a2c2c974eb`),
ran the released binary on stand-ins for `pnpm`,
`uv`,
`rustup`,
the `bin` CLI and `cargo`,
and named one High,
one Medium and five Lows,
F1 to F7.
It was another agent of the same vendor as the coordinating session,
so a second pass and not an independent review.
Its report and transcripts are scratch and expire a day after their last change,
so what this round leaned on from them is restated here,
and every red and green below is this round's own:
a fixture of throwaway home,
`XDG_*`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
stand-ins only,
one process per run in its own capped scope,
and no real package manager,
network or toolchain folder.

Between the read and this round,
`af4df12193` (the merge that answered the alpha.24 read) moved several things the read touched,
so this round's first act for each finding was a run on `main`'s build,
which is `a4cffe6940` built from its own copy of the crate,
to see whether it still stood.
This round's binary is that commit plus the changes below.

### What `af4df12193` had already closed

- A checkout that drops a row no longer removes the install the machine-wide lock still declares:
  a repository scope reads the machine-wide scope's lock as a known lock
  (`scope.other_scope_lock`).
  Run:
  the checkout's lock drops `npm:foo` and `pipx:bar` while the machine-wide lock still declares both,
  and both stay,
  each line naming the machine-wide lock.
- The other direction stands,
  and this round did not change it:
  the machine-wide scope reads no checkout's lock,
  so `install --global` removes an install a checkout still declares,
  and that checkout's `list` then reads `drift`.
  A person's remedy today is the `install` that checkout runs itself (its next `toolchain:install`),
  which installs it again from its own lock;
  closing it for good would mean the machine-wide scope reading every checkout it cannot list,
  which stores a list of checkouts in the machine-wide scope's own files,
  and this round answers it rather than storing that.
- A row moved to another route whose new install failed no longer removes the old install:
  only a run that made the new one removes it.
  Run:
  `bar` moved from `mpm-uvx` to `mpm-pnpm` with `pnpm add` refused,
  the uv tool stays with `this run's install of its row failed`,
  and the night pnpm works the uv tool leaves and names both installs.
- `prune --managers` no longer renews the record of a row that moved,
  so F2's second case was closed before this round:
  run,
  and the record still names the version the manager holds.

### F1 (High): an unreadable known lock no longer fails a night whose installs succeeded

What stood on `main`:
with one stale entry in the checkout's record,
`install`,
`list`
and `prune --managers` ended 1 on a lock that is not JSON
(merge-conflict markers,
an empty file,
a file cut short),
on a locked worktree whose directory is gone,
and on a scope root that is no git work tree.
The daily update runs `toolchain:install` as a hard step of its `repository toolchain` group,
so that state failed the group every night until a person repaired that worktree,
after every install had succeeded.
The words in the locked-and-gone case named `git worktree prune`,
which does nothing to a locked entry
(run:
the entry is still `locked`),
and `--lock`,
which `install` does not take.

What this round changed:
an unreadable known lock is an `UnreadableLock` carrying the file,
what is wrong with it and the remedy for that state,
and the plan keeps every entry it would have judged.
Each kept entry is one line of the report,
and the command's status is that of its installs and its removals.

The pick,
with the owner's veto open,
is a line with status 0 and not a failure.
The way not taken is exit 1 with a remedy that works:
it would still end the daily update's hard step every night for one worktree's lock,
which is the defect the finding names.
What the pick costs:
an install an unreadable lock may still want stays until that lock is readable,
so a removal can wait for a person,
and each run says so in one line per kept entry.

The one refusal that stays is a `--lock` file a person named that is not there:
they typed that path,
and only they can say which file they meant.
`prune --toolchain` keeps its refusal too:
it deletes directories,
a person runs it at a terminal,
and the same words are a remedy they can act on there.

A discovered lock that is not there still names nothing,
which this round left as it was and wrote down:
a worktree with no lock declares no row,
which is what its own lock says,
and a worktree started with `--no-checkout` names nothing for the seconds before its files are written.
That worktree's own repair install puts back what the state made look unwanted.

Run,
each state in its own account with a stale entry and one other worktree:
merge-conflict markers,
zero bytes,
a file cut short,
a locked worktree with no directory,
a worktree whose directory is away and prunable,
a scope root that is no git work tree,
a worktree with no lock file,
and four worktrees on older commits of the real lock.
Every one ends 0 and keeps both installs,
with one line per install and the remedy for the state.
Controls:
`a_lock_that_cannot_be_read_keeps_every_install_and_says_so`,
`a_lock_left_in_the_middle_of_a_merge_keeps_every_install_and_gives_the_remedy`,
`a_worktree_whose_directory_is_gone_keeps_every_install_and_names_unlock_not_prune`,
`a_checkout_git_cannot_list_keeps_every_install_and_says_which_command_to_run`,
`a_lock_that_cannot_be_read_names_the_other_locks_too_when_there_are_more`,
and end to end `a_known_lock_that_cannot_be_read_leaves_the_install_and_exits_zero`
and `a_locked_worktree_whose_directory_is_gone_keeps_the_install_and_names_a_remedy_that_works`.

### F2 (Medium): the record follows only an install this run made

What stood on `main`:
a run whose lock moved to a version a person had already installed installed nothing,
and still renewed the record to that version.
The night the row left,
the tool read the person's install as its own and removed it.
Run:
the person runs `pnpm add --global foo@1.1.0`,
the lock moves to `1.1.0`,
the run says the record follows the row,
and the removal takes the person's install.

What this round changed:
the plan is told what this run installed and what it failed,
and an entry is renewed only for a row this run installed or completed.
A row at a version this run did not install keeps the record naming what this tool put there,
and one line says the install came from somewhere else.
A replaced install leaves only when this run made the new one,
which also covers a toolchain that was already on the machine when a channel moved.
Controls:
`an_install_run_that_installed_nothing_does_not_renew_the_record`,
`an_install_a_person_made_at_the_new_version_stays_when_the_row_leaves`,
and the end-to-end `a_rust_row_whose_channel_moved_keeps_the_earlier_toolchain`,
whose assertion changed:
the other worktree installed the second channel first,
so this checkout's record now keeps naming the toolchain this tool installed.

### F3 (Low): `list`'s summary counts what it keeps

What stood on `main`:
the summary counted only the installs `install` would remove,
so two installs kept because a worktree's lock names them were named one line each above a summary
that read `3 tools in sync` alone.

What this round changed:
two more clauses,
one for the installs a known lock still names and one for the installs a lock nobody could read may name,
each with its own verb.
Controls:
`list_names_an_install_it_keeps_because_a_known_lock_still_asks`
and `list_counts_an_install_a_lock_it_could_not_read_keeps`.

### F4 (Low): the raw lock reader asks the decoded lock's question

What stood on `main`:
a uv tool another worktree spelled `pipx:Bar` was removed though uv treats `Bar` and `bar` as one tool,
and a row for another operating system kept an install for ever.

What this round changed:
a uv tool is compared by its lower-case name,
and a row whose `os` excludes this machine's family names no install here,
which is the question the decoded lock asks before it installs anything.
The away directory became F1's unknown lock,
so it keeps what its lock might name.
The `os` filter was written too strictly at first and the many-worktree fixture caught it:
the lock of `e7e3be50ab` spells `"os": null` on every row,
and a reader that refused `null` made every worktree on an older commit unreadable.
An absent `os` and a `null` one are the same thing now,
and a string where the list belongs is still refused.
Control:
`a_row_whose_os_is_null_names_its_install`.
Controls:
`a_uv_tool_another_lock_spells_with_a_capital_is_named`
and `a_row_for_another_operating_system_names_no_install_here`.

### F5 (Low): a rustup channel that moved leaves nothing unnamed

What stood on `main`:
a rustup row was read as still asking for its install whatever channel it named,
so a channel that moved left the older toolchain on the machine in no record,
with no line,
and `cargo-shadow lean` never comes for a numbered release.

What this round changed:
a rustup row asks for the channel it names now,
so a channel that moved is a replaced install.
A numbered release or the bare `nightly` leaves once the new one is made,
with the line that names both,
and a dated nightly is forgotten with the line that names `cargo-shadow lean`.
Run:
`1.80.0` to `1.81.0`,
where the removal happens and names the row's new toolchain,
and `nightly-2026-11-27` to `nightly-2026-11-28`,
where the older nightly is forgotten with lean's line and no `rustup` call is made.
Controls:
`a_rustup_channel_that_moved_leaves_the_older_toolchain_once_the_new_one_is_installed`,
`a_dated_nightly_whose_row_moved_is_left_to_lean_with_the_sentence`,
and `list` and `prune --managers` print the same lines without touching anything.

### F6 (Low): the sentence says when `cargo-shadow lean` runs

What stood on `main`:
the line said a dated nightly is retired by `cargo-shadow lean` once no checkout pins it,
and nothing on this machine starts lean on a schedule,
so a person who read it and waited would keep every night's toolchain.

What this round changed:
the sentence says the retirement happens when that command runs and that nothing starts it for you.
Control:
the same tests as F5,
which assert the words.

### F7 (Low): one list of the dates lean retires, held by both crates

What stood on `main`:
the dated-nightly rule is a copy in each crate,
and no control tied them together:
a change in either copy left the other silent,
and the first thing to notice would be a nightly this tool removes or one lean never retires.

What this round changed:
`package/mpm-shadow/cli/src/toolchain/manager_installs/dates_lean_retires.txt` holds the names,
one per line with `+` or `-`,
and `package/cargo-shadow/cli/src/dates_lean_retires.txt` is its copy,
because the two crates are published separately and neither can read the other's files.
Each crate's control reads its own copy against its own predicate,
so a change to either copy of the rule fails there,
and `the_two_copies_of_the_dates_lean_retires_are_one_file` fails when either list changes alone.
The way not taken is one published crate both depend on:
it removes the copies,
and it needs a third crate released before either CLI can use it.
Controls:
`only_the_names_cargo_shadow_retires_are_dated_nightlies` in both crates,
and `the_two_copies_of_the_dates_lean_retires_are_one_file`.

### The README's passages this round changed

- The record's version follows a row only for an install this run made,
  with the line a version a person installed first prints,
  and why that is what keeps a person's install on the night the row leaves.
- A channel is an install of its own:
  a row that moved to another channel asks for another install,
  and the sentence says what happens to the one it left.
- A known lock that cannot be read keeps every install and is one line per entry,
  with the file,
  what is wrong with it and a remedy that works for that state:
  `git worktree unlock` and `git worktree remove` for a locked entry whose directory is gone
  (`git worktree prune` leaves it alone),
  the merge or the commit for a lock that is not JSON,
  and the command for a checkout git cannot list.
- The command's status is that of its installs and its removals,
  never that of a lock it could not read,
  and the one refusal is a `--lock` file a person named that is not there.
- A worktree with no lock file declares nothing,
  and its own next `install` puts back what that made look unwanted.
- `cargo-shadow lean` retires a dated nightly when that command runs,
  and nothing starts it.
- A rustup channel that is not a dated nightly leaves with its row and leaves too when the row moves.

### What a full run reads and removes on a repository with a dozen worktrees

One fixture repository:
`main`,
three worktrees on the lock main has,
three on older commits of the real lock,
one mid-merge whose conflict is in the lock,
one locked with its directory gone,
one with no lock file,
one away and prunable,
one naming `pipx:Bar`,
and one naming `npm:foo` for macOS only.
Main installs `npm:foo` and `pipx:bar`,
two worktrees hold a copy of main's record,
then main's lock drops both rows.

On `main`'s build all three verbs end 1 with the locked-and-gone worktree,
and nothing is removed.
This round's build ends 0 in all three,
keeps both installs,
prints one line per install naming the locked worktree and the remedy,
says `and 2 more locks could not be read`
(three locks could not be read:
the mid-merge one it names,
one whose directory is gone and locked,
and one that is away and prunable),
and `list`'s summary counts the two installs as kept because a lock could not be read.
The record and both managers still hold what they held.
The transcript itself is scratch and expires;
what the three verbs printed is above,
and every count and line here is this round's own.

### What this round did not run

- The released `0.2.7-alpha.26` archive:
  every red is this branch's build with one rule planted back,
  and every green is this branch's build.
- A real `pnpm`,
  `uv`,
  `rustup`,
  `bin` or `cargo`,
  and no network at all.
- The daily update itself:
  what it does with a failing hard step is the read's inference from
  `daily-update-plan.ts` and this round did not re-read it.
- `cargo package` of either crate:
  the two copies of the name list are inside each package's own directory and are read by `include_str!`,
  which is what kept this from being a path outside one crate.
- Windows and macOS.

## The alpha.26 read: a bare channel beside a dated sibling, a uv name spelled another way, an empty mount point, and every finding fixed or answered (read written 2026-11-29T06:42:41-05:00)

First shipped:
`0.2.7-alpha.26` carried the three rounds above
(the merges `2ba4fa505d`,
`af4df12193` and `a6002716c3` are ancestors of its release commit `ea62e3434a` and none is an ancestor of
`0.2.7-alpha.25`'s `a2c2c974eb`);
this round's changes first ship in `0.2.7-alpha.27`,
whose release commit is `997efdbf10`,
made at 2026-11-29T18:06:27Z,
and which carries all three of them.
Its tag `monochromatic-mpm-shadow-v0.2.7-alpha.27` is at `768f810981`.
The line read "the release the owner makes next,
which is not published",
from that round until this release,
and that is the stale reading the alpha.27 read's L8 named;
this line is what this release's own check was meant to bring up to date.

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.26` from 2026-11-29T06:01:48-05:00 to 06:42:41-05:00,
ran the released archive on stand-ins for `pnpm`,
`uv`,
`rustup`,
the `bin` CLI and `cargo`,
and named no High,
three Mediums (M1 to M3) and four Lows (L1 to L4).
It was another agent of the same vendor as the coordinating session,
so a second pass and not an independent review,
and its folder expires a day after its last change:
what this round leaned on from it is restated here,
and every red and green below is this round's own.

This round's binary is `1c7ec8f2528ef7c0cc5044fa7066666282f8393e`'s build (2026-11-29T07:03:20-05:00) with the changes
below,
run on fixtures of a throwaway `HOME`,
`XDG_CACHE_HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_STATE_HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
a fixture repository whose `git` had its own `HOME` and `XDG_RUNTIME_DIR`,
stand-in managers only,
one process per run in its own capped scope,
and no real package manager,
network or toolchain folder.
The red arm of every finding is that same binary before the changes,
kept as `bin/prefix/mpm-shadow` while the round ran;
the released `0.2.7-alpha.26` archive was downloaded from its GitHub release,
checked against its `sha256sums.txt`,
and used only for the healthy comparison below.

### What the read found, in its own words

- M1,
  Medium:
  "a bare rustup channel row that leaves while any toolchain named `<channel>-...` is installed (a dated nightly
  beside the bare `nightly`) removes the toolchain and then `install` ends 1,
  on every later run."
- M2,
  Medium:
  "a uv tool another worktree's lock spells with an underscore (`foo_bar`;
  the dot spelling `foo.bar` too,
  but it is the weaker case) where the record has `foo-bar` is removed by `install` and by the real `prune --managers`;
  only the capital-letter half of the alpha.25 read's F4 is closed."
- M3,
  Medium:
  "a listed worktree whose directory is an empty mount point (its disk is not mounted) names nothing,
  so `install` and the real `prune --managers` remove installs only that worktree's lock names."
- L1,
  Low:
  "the line for a lock that is cut short or empty names `mpm-shadow lock`,
  which is no command in either release
  (exit 2)."
- L2,
  Low:
  "with several unreadable locks the line names the first and says only \"and N more locks could not be read\"."
- L3,
  Low:
  "the release carries three rounds of work (the alpha.23,
  alpha.24 and alpha.25 reads);
  the GitHub release body lists none of them and the commit subject names only the last."
- L4,
  Low:
  "two states still end `install` non-zero after every install succeeded,
  an own record file that is not JSON and a manager that refuses a removal."

### What rustup prints, and how it names a toolchain

Run:
real `rustup 1.29.3 (2026-11-11)` in a throwaway `RUSTUP_HOME` under this round's scratch folder.
`rustup toolchain install 1.80.0` printed `1.80.0-x86_64-unknown-linux-gnu installed` and left that directory name,
and `rustup toolchain install 1.80.0-beta.1` left `1.80.0-beta.1-x86_64-unknown-linux-gnu`,
so `rustup toolchain list` read:

```text
1.80.0-beta.1-x86_64-unknown-linux-gnu
1.80.0-x86_64-unknown-linux-gnu (active, default)
```

After `rustup toolchain uninstall 1.80.0` the listing still held
`1.80.0-beta.1-x86_64-unknown-linux-gnu (active, default)`,
which is the state M1 describes with a real producer:
a name that begins with `1.80.0-` is still listed after `1.80.0` went.
The same throwaway home showed that a custom toolchain's own name is printed as it is
(`nightly-mytoolchain`),
which is why a name that only begins with a channel says nothing about it.
Read from rustup's own source:
`src/cli/common.rs`,
`list_toolchains`,
prints `toolchain.to_string()` with ` (active, default)`,
` (default)` or ` (active)` after it,
and `src/config.rs`,
`list_toolchains`,
collects the names of the directories under `toolchains/` that parse as a `ToolchainName`;
`src/dist/mod.rs`,
`ParsedToolchainDesc`'s regex,
reads `<channel>[-<date>][-<target>]`,
`PartialToolchainDesc::resolve` fills the host triple in,
`ToolchainDesc`'s `Display` writes it back,
and `src/dist/target_tuple.rs`,
`PartialTargetTuple::new`,
accepts a target only when its arch,
os and env are names from `src/dist/target_tuple/known.rs`.
One consequence this round met on the way and did not change:
`rustup toolchain list` re-installs a missing toolchain that is the default,
so a person who removes the default toolchain and then lists has it back.

### M1: a bare channel is named only by the toolchain that channel resolves to

Held,
and fixed.
The red,
on the pre-fix build,
in three variants and with a control
(each an account of its own,
`install`,
then the row's lock drops `rust`):

- the bare `nightly` installed beside `nightly-2026-11-16`:
  `toolchain install: rust failed: `rustup toolchain uninstall nightly` exited 0 for the rustup toolchain nightly
  (installed for the row rust), but rustup still lists it at nightly; check that rustup can remove it, then run the
  command again`,
  exit 1,
  and exit 1 again on the second `install`,
  while `list` said `leftover  would remove the rustup toolchain nightly`.
- a person who had already removed the bare `nightly`,
  with `nightly-2026-11-16` still installed:
  `list` said `would remove` for a toolchain that is not there,
  and `install` ended 1 on both runs with the same sentence.
- `1.80.0` installed beside `1.80.0-beta.1`:
  the same failure for `1.80.0`,
  exit 1 on both runs.
- control,
  the bare `nightly` and no sibling:
  exit 0,
  and `removed the rustup toolchain nightly (it was installed for the row rust, which no row of the lock
  declares any more)`.

Green after the change,
the same four accounts:
all three variants end 0 in `list`,
`prune --managers --dry-run` and both `install` runs,
the sibling toolchain stays installed,
and each leaves its own record:
- `removed the rustup toolchain nightly (…)` beside the untouched `nightly-2026-11-16`;
- `forgot the record of the rustup toolchain nightly (it was installed for the row rust): rustup no longer lists it`
  for the variant where the person had removed it;
- `removed the rustup toolchain 1.80.0 (…)` beside the untouched `1.80.0-beta.1`.

The mechanism:
`the_rustup_answer` took any listing row that began with `<channel>-` for the channel,
so the uninstall succeeded and the read-back found the sibling.
`what_a_rustup_name_names.rs` now reads each row the way rustup parses one
(channel,
optional `YYYY-MM-DD` date,
then a target tuple of names rustup lists) and answers the channel text the row stands for,
which is compared with the entry's channel.
The arch,
os and env names are rustup 1.29.3's,
copied into `rustup_target_tuple_parts.txt` beside the reader because rustup decides "official toolchain" by
membership in them,
and the control that every name of that list is accepted in its own place,
plus the three real listing rows,
is `the_names_a_real_rustup_listed_stand_for_the_channel_each_was_installed_as`,
`a_name_that_only_begins_with_a_channel_is_not_that_channel` and
`every_name_rustup_builds_a_target_tuple_out_of_is_one_alone`.
The unit control that failed first is
`a_rustup_listing_names_a_channel_only_by_the_toolchain_that_channel_resolves_to`:
`"nightly" against ["nightly-2026-11-16-x86_64-unknown-linux-gnu"] answered Listed { version: "nightly" }`.
What it costs:
the list of names is a copy of a foreign crate's internals and is not tied to it by a test,
so a rustup release that adds an arch leaves this crate reading that name as no tuple,
which forgets the record entry without removing the toolchain rather than failing the night;
and a custom toolchain named of the shape `<channel>-<arch>-<os>` is read as the channel.

### M2: a uv tool is compared by uv's own name

Held,
and fixed.
The red,
on the pre-fix build:
the checkout installed `pipx:foo-bar`,
recorded it,
and a registered worktree's lock named the same tool another way;
main's lock then dropped the row.
With the worktree spelling `foo_bar`:
`toolchain install: removed the uv tool foo-bar 2.0.0 (…)`,
exit 0,
and the uv tool was gone from the manager.
With `foo.bar` the same.
Controls in the same run:
`pipx:Bar` named `bar` was kept before the change and after it,
`foo-bar` named as the record spells it was kept,
and a worktree naming no such tool removed it.
Green after the change:
`foo_bar` and `foo.bar` are kept with
`left the uv tool foo-bar 2.0.0 alone: the lock <worktree>/toolchain.lock.json still names it (it was installed for
the row pipx:foo-bar)`,
the two controls keep their answers,
and the spelling that names another tool is still removed.

What uv really does,
run:
real `uv 0.13.10 (x86_64-unknown-linux-gnu)` in throwaway `UV_TOOL_DIR` and `UV_TOOL_BIN_DIR` folders printed
`python-dotenv v1.2.4` for `uv tool install python_dotenv`,
filed the tool in a folder named `python-dotenv`,
and removed it for `uv tool uninstall python_dotenv`;
a dotted and an underscored spelling of a package without entry points both resolved to `typing-extensions`.
Read from uv's source:
`crates/uv-normalize/src/lib.rs`,
`normalize`,
lower-cases `A` to `Z` and turns every run of `-`,
`_` and `.` into one `-`
(PEP 503,
"Normalize Names"),
and `crates/uv-tool/src/lib.rs`,
`tool_dir`,
keys the folder by a `PackageName`,
which is that normalised text.
The mechanism:
`the_uv_name` is now the one rule at every place this crate compares a uv name:
`parse_uv_tool_list` keys the listing by it,
`the_manager_answer` looks the record's package up by it,
`what_the_known_locks_name` keys and looks up the raw lock's names by it,
and the sync's own observer (`uv_key`) asks by it.
Controls:
`a_uv_tool_another_worktree_spells_with_an_underscore_or_a_dot_is_the_tool_the_record_names` (failed first with
`foo_bar: the line names the lock that still asks for it` on a plan that had already removed the tool),
`every_run_of_the_three_separators_becomes_one_hyphen_and_the_rest_is_lower_case`,
`the_letters_outside_ascii_and_the_separators_inside_a_name_are_left_alone`,
and `uv_tool_rows_are_keyed_by_uvs_own_name_and_binary_rows_are_skipped`,
which failed first with `left: None, right: Some("1.0.0")` for the row `meta-package-manager`.
What it costs:
the fold is applied to names uv would refuse (an empty name,
a name of punctuation only),
which no lock can hold because uv cannot install one.

### M3: an empty mount point is a lock that could not be read

Held,
and fixed.
The red,
on the pre-fix build:
the checkout installed `npm:foo` and `pipx:bar`,
a registered worktree's lock named both,
and that worktree's directory was replaced by an empty directory
(git still listed it and marked it `prunable gitdir file points to non-existent location`).
Main's lock then dropped both rows:
`list` said `would remove` for both,
`prune --managers --dry-run` said the same,
and `install` removed both installs,
exit 0.
Controls in the same run:
the worktree's directory gone (prunable) kept both,
the worktree there with its lock kept both.
Green after the change:
both installs stay,
and each kept install's line is
`… is behind the worktree <dir>, which git lists and marks prunable while its directory is still there (an empty
directory is what an unmounted disk and a worktree a person emptied both leave), so it cannot be read, so nothing it
might still ask for is removed; mount that disk if the worktree is on one, or run `git worktree prune` if it is gone`.

What tells an empty mount point from a worktree a person emptied on purpose:
nothing this crate can see.
Both leave a directory that is there,
holds no `.git` entry,
and that `git worktree list --porcelain` still lists and marks prunable,
because the `.git` file the entry points at is gone;
an entry git does not mark prunable still has its `.git` and its lock is read as before.
So the two are never told apart:
a listed worktree that is prunable while its directory stands keeps everything its lock might name,
and the line says both readings and the two remedies.
The cost is a worktree a person emptied on purpose:
its installs stay until that entry is pruned,
and then the next run removes what nobody names.
A directory git no longer lists is not a worktree of this repository and names nothing.
Controls:
`a_listed_worktree_whose_directory_holds_no_git_is_a_lock_that_could_not_be_read` (failed first with a plan that
asked the manager about the install because the mount point had named nothing),
and its own second half,
`a path git does not list names nothing: Retirement { removed: [], … }`,
which failed first on the pre-fix reader for the first half only;
`the_worktree_list_gives_each_lock_and_names_a_worktree_it_could_not_read` still holds the three states it held.

### L1: the remedy names the repair that works there

Held,
and fixed.
The red,
on the pre-fix build:
`mpm-shadow lock` exited 2 with `error: unrecognized subcommand 'lock'`,
and the line for a lock that is not JSON ended
`restore it from a commit; `mpm-shadow lock` in that checkout writes it again from its plan`.
`update` is no better as a remedy:
with the checkout's own lock cut short,
`mpm-shadow update` exited 2 with `is not valid JSON: EOF while parsing a string at line 6 column 27`,
because it reads the lock before writing it.
Green after the change:
the sentence ends
`finish or abort the merge or edit that left it so, or put the committed copy back with `git restore --
toolchain.lock.json` in that checkout`,
and plain `git restore -- toolchain.lock.json` in that checkout put the lock back:
`list` then ended 0.
Control:
the same account,
the same cut-short lock,
run before and after the change:
`l1-remedy` holds both,
and the `git restore` step is the same in both.
What it costs:
the remedy is a git command,
so a checkout that is not a git repository has only the first half of the sentence.

### L2: every unreadable lock is named in a line of its own

Held,
and fixed.
The red,
on the pre-fix build,
with three unreadable locks (a worktree mid-merge,
one whose lock was cut short,
one locked with its directory gone):
every kept install's line named the locked one and ended `and 2 more locks could not be read`,
and neither of the other two files was named in any line.
Green after the change:
each kept install's line reads
`left the pnpm package foo 1.1.0 alone: 3 known locks could not be read, so nothing they might still ask for is
removed; each is named below`,
and three further lines name the three files,
each with its own state and its own remedy,
starting `a known lock could not be read: the lock <file> …`.
A single unreadable lock keeps the shape it had,
and its entry's line still names it.
Controls:
`every_unreadable_lock_is_named_in_a_line_of_its_own` (failed first on the pre-fix build:
no line held the mid-merge file),
`a_lock_that_cannot_be_read_names_the_other_locks_too_when_there_are_more` (written by the alpha.25 round for the
count,
and now holding both files and the count),
and `a_lock_that_cannot_be_read_keeps_every_install_and_says_so`,
which holds the one-lock shape unchanged.

### L3: what the next release's note must hold, and where this repository records it

Held,
and answered in the record rather than in a release page:
this round published no release and edited no GitHub release body.
What was found:
`0.2.7-alpha.26`'s release body reads
`monochromatic-mpm-shadow v0.2.7-alpha.26. Not published to crates.io: a version labelled alpha or beta goes to
GitHub releases only.. Linux only (x86_64 and aarch64 gnu). Verify an archive with sha256sum --check against the
checksums file or with gh attestation verify.`
(read with `gh release view` on 2026-11-29),
which names no change,
while the release commit's subject names the alpha.25 round alone.
The requirement this round wrote into `README.md`,
section "What a release note must hold":
a release that carries more than one round names the newest round and this file in its note,
every round it carries has a section here that says which release first shipped it,
and no round ships whose section is missing;
the check before a release is a reading of this file.
The three sections above and this one carry a `First shipped:` line for exactly that.
What it costs:
a reading is not a test,
so nothing fails when a release ships a round whose section is missing;
the alternative would be a `file-enforcer`-style check over the record against `git merge-base`,
which this round did not build.

### L4: the two states that still end `install` non-zero after every install succeeded

Both held as the read found them,
and both answered from the record that decided them,
not changed:

- An own record file that is not a record.
  `install`,
  `list` and `prune --managers --dry-run` end non-zero with the file's own sentence,
  before and after this round
  (`a_record_this_release_cannot_read_is_refused_with_both_ways_out` holds it at the unit level).
  The record that decided it is this file's alpha.24 section,
  M6,
  whose words are "the run stops until a person acts,
  because reading a damaged record as empty would make every recorded install invisible."
  It still stands:
  the file is the only memory of what this tool installed through a manager,
  so a run that read it as empty would remove nothing and would also forget nothing,
  and a run that refused to stop would have to guess.
  The two ways out remain the ones the sentence names.
- A manager that refuses a removal,
  or still lists the install afterwards.
  `install` ends non-zero with the manager's own words on every run until the manager can remove it.
  The record that decided it is `README.md`,
  "A removal the manager refuses,
  or one its own listing still shows afterwards,
  fails that row and ends `install` non-zero with the manager's own words;
  the entry stays,
  so the next run tries again."
  It still stands:
  the alternative is reporting a removal this tool did not see,
  and the read's M1 was a defect inside that rule rather than a fault in it,
  which this round fixed above.
  The `README.md` sentence the read checked,
  "a night whose installs all succeeded is a night that succeeded",
  is about unreadable locks and says nothing about these two.
  This paragraph said "the README now says so in the same place",
  and the alpha.27 read found no such change in that passage (L7):
  the diff of `ea62e3434a..997efdbf10` holds no line about the two states there,
  and neither does the list of passages this round changed.
  Both states are named in the README where they were named before this round:
  the bullet on a removal the manager refuses,
  and the bullet on a record this release cannot read.

### The README's passages this round changed

- The remedy for a lock that is not JSON or was cut short names `git restore -- toolchain.lock.json` in that checkout,
  and says that no verb of this tool rewrites a lock it cannot read.
- A registered worktree whose directory is an empty mount point is a lock that could not be read,
  with its line and both remedies,
  and the sentence about a worktree whose directory is there and whose lock file is not now says the `.git` entry
  has to be there too.
- A uv tool is compared by the name uv uses,
  with every run of `-`,
  `_` and `.` folded into one hyphen.
- A rustup row's channel is matched by the toolchain that channel resolves to,
  with the dated sibling,
  the beta of a numbered release and a custom name each read as what they are.
- With several unreadable locks,
  each kept install's line carries the count and every lock has a line of its own.
- A new section,
  "What a release note must hold",
  states where a multi-round release's content is recorded and what its note names (L3).

### The released binary against this branch's build, on a healthy fixture

Both arms ran the same scenario in accounts of the same layout:
a checkout that installed `npm:foo` and `pipx:bar` through stand-ins,
a second registered worktree whose lock names both,
then `install`,
`install` again,
`list` and `prune --managers --dry-run`.
Compared after normalising the account path and the binary label:
no difference at all,
in the lines printed or in the exit statuses.
The probe that shows the comparison can see a difference is the same scenario with the worktree's lock spelling
the uv tool `foo_bar`:
the released binary prints `leftover  would remove the uv tool foo-bar 2.0.0 (…)`,
`list` ends 1,
`install` removes the tool (`removed the uv tool foo-bar 2.0.0 (…)`) and leaves the manager empty,
while this branch's build keeps it,
names the worktree's lock,
and ends 0.
What this does not show:
any state the fixes were not written for,
and the four verbs neither arm ran (`update`,
`outdated`,
`verify-archive` and the bare `prune`).

### What this round did not run

- A real `pnpm`,
  `bin` or `cargo`,
  and no network from any build of the tool:
  the real `rustup` and `uv` invocations above are those programs on throwaway homes,
  not a test of the tool.
- An actual unmounted ZFS clone:
  the mount point was an empty directory git marks prunable,
  which is what a clone whose disk is not mounted leaves,
  and no ZFS command ran.
- The daily update:
  that it runs `mpm-shadow install` as a hard step is the read's reading of `daily-update-plan.ts`,
  and this round did not re-read it.
- `prune --toolchain`,
  the bare `prune`,
  and every archive,
  cargo-git or network install route.
- Windows and macOS.

## The alpha.27 read: an unmounted locked clone keeps its installs, a channel is resolved with the host tuple, and every finding fixed or answered (read written 2026-11-29T14:01:49-05:00)

First shipped:
`0.2.7-alpha.28`,
release commit `362da2fef1` (2026-11-29T23:17:06Z),
published 2026-11-29T23:20:10Z as `monochromatic-mpm-shadow-v0.2.7-alpha.28`,
after this round's merge `a5861d0677` of 2026-11-29.
On the repository's own checkout the released binary's `list` (68 lines)
and `prune --managers --dry-run` (one line) printed what the installed `0.2.7-alpha.25` printed,
with no line differing and status 0 each,
and neither named a removal.
`0.2.7-alpha.27`'s release commit `997efdbf10` is where the round began,
and this round's commits come after it.

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.27` from 2026-11-29T13:17:26-05:00 to 14:01:49-05:00,
ran the released archive on stand-ins for `pnpm`,
`uv`,
`rustup`,
the `bin` CLI and `cargo`,
and named one High (H1),
one Medium (M1) and eight Lows (L1 to L8).
It was another agent of the same vendor as the coordinating session,
so a second pass and not an independent review,
and its folder expires a day after its last change:
its findings are carried here in its own words,
and every red and green below is this round's own,
on fixtures of a throwaway `HOME`,
`XDG_CACHE_HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_STATE_HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
a fixture repository whose `git` had its own `HOME` and `XDG_RUNTIME_DIR`,
stand-in managers only,
one process per run in its own capped scope,
and no real package manager,
network or toolchain folder.
The red arm of every finding is this round's build before its changes,
kept beside the fixtures while the round ran;
the released `0.2.7-alpha.27` archive was downloaded from its GitHub release,
checked against its release's `sha256sums.txt`,
and used only for the healthy comparison below.

### What the read found, in its own words

High 1,
Medium 1,
Low 8.
The read's own list follows,
copied as it stands,
so the backticks and the line breaks in it are the read's.

```text
- H1 (High): an unmounted managed clone, as the wrapper's own design leaves it (a registration locked from its first moment,
  a slot folder that shows only the underlay `.git` pointer, no lock file), and the locked empty mount point, are read as a lock
  that names nothing, so `install`, the real `prune --managers` and the real `prune --toolchain` remove what only that worktree's
  lock names. The release closes only an unlocked, prunable, empty directory, which that design does not produce. Not a
  regression. Evidence `s20-real-stub_only_locked-a27.txt`, `s20-real-empty_locked-a27.txt`.
- M1 (Medium): a bare or numbered rustup channel row that leaves while the same channel is installed for **another target** makes
  `install` end 1 on every run, after its installs succeeded. The release closes the dated, beta and custom-name siblings and not
  this one. Not a regression. Evidence `s23-bare-beside-other-target-a27.txt`, `s21-rustup-rows-matrix-a27.txt`.
- L1 (Low): the remedy `git restore -- toolchain.lock.json` is refused by git in a mid-merge worktree (the README's "ordinary
  case") and names a checkout that does not exist for the machine-wide lock. Evidence `s24-midmerge-a27.txt`,
  `s27-mid-merge-candidate-remedies.txt`, `s24-machinewide-a27.txt`.
- L2 (Low, regression): a rustup row whose channel text carries the host's own target (`1.80.0-x86_64-unknown-linux-gnu`) was
  removed with its row by alpha.26; alpha.27 forgets the record with the false words "rustup no longer lists it" and leaves the
  toolchain installed. Evidence `s21-rustup-rows-matrix-a27.txt`, `s21-summary-counts.txt`.
- L3 (Low, partly new): the rustup name reader takes a version followed directly by a tuple (`1.80.0linux`) and a trailing hyphen
  (`nightly-`) for the channel; rustup treats both as custom names. Evidence `s21-summary-counts.txt`.
- L4 (Low, not a regression): two locks that spell one rustup toolchain two ways (`stable`, `stable-gnu`) are compared by exact
  text, so the toolchain another lock names is removed. Evidence `s26-one-rustup-toolchain-two-spellings-a27.txt`.
- L5 (Low): a uv row whose packageId carries an extra or a version (`foo-bar[baz]`, `foo-bar==2.0.0`) names the tool by uv's own
  rule, and alpha.27 removes the tool; no release can install that row, so no working lock is hurt. Evidence
  `s22-uv-name-pairs-a27.txt`, `s22b-a-row-whose-package-id-carries-an-extra-or-a-version-installs-or-not.txt`.
- L6 (Low, unaccounted change): `prune --toolchain` now refuses (exit 1) for every prunable worktree entry whose directory stands,
  including one whose lock is readable; the record says the round did not run `prune --toolchain`, and the line says the lock
  "cannot be read" where it is there. Evidence `s20-probe-gitfilegone_lockthere-a27.txt`, `s20-summary.txt`.
- L7 (Low, record): the record says the README now says, in the same place, that two states still end `install` non-zero; the
  README diff holds no such change. Evidence `survey/readme-and-record-lines-for-l7-and-l8.txt`.
- L8 (Low, record): at the release commit the record's section on the alpha.26 read still says its changes first ship in "the
  release the owner makes next, which is not published", so the README's own pre-release check cannot pass by reading.
  Evidence `survey/readme-and-record-lines-for-l7-and-l8.txt`.
```

The read's two questions,
in its words,
are whether an alpha.27 `install` can end non-zero after every install succeeded,
and whether alpha.27 can remove an install a lock still names.
Its answers were yes to both:
the second in the two locked states of H1,
for `install`,
`prune --managers` and `prune --toolchain`.
This round's answer is no to both:
the locked states keep what their lock may name,
and a channel installed for another target ends `install` 0.

### What rustup prints, and how it names a toolchain with a target

Run:
real `rustup 1.29.3 (2026-11-11)` on this machine in a throwaway `RUSTUP_HOME` whose `toolchains/` folder held
`1.80.0-x86_64-unknown-linux-gnu`,
`1.80.0-beta.1-x86_64-unknown-linux-gnu`,
`nightly-2026-11-16-x86_64-unknown-linux-gnu` and `nightly-mytoolchain`.
`rustup show` printed,
as its first line,
`Default host: x86_64-unknown-linux-gnu`,
then `rustup home:  <the throwaway folder>` and one row per installed toolchain;
`rustup toolchain list` printed the four names,
`nightly-mytoolchain` exactly as it is,
and `rustup toolchain uninstall 1.80.0` printed two lines,
`info: uninstalling toolchain 1.80.0-x86_64-unknown-linux-gnu` and `info: toolchain 1.80.0-x86_64-unknown-linux-gnu
uninstalled`,
and left `1.80.0-beta.1-x86_64-unknown-linux-gnu` and the rest listed.
A second throwaway `RUSTUP_HOME` holding only `1.80.0-x86_64-unknown-linux-musl` showed the state M1 describes:
`rustup toolchain uninstall 1.80.0` removed `1.80.0-x86_64-unknown-linux-gnu` and the musl row stayed listed,
and `rustup toolchain uninstall 1.80.0-x86_64-unknown-linux-musl` was needed to remove that one.

Read from rustup's own source (tag `1.29.3`):
`src/cli/rustup_mode.rs`,
`show`,
writes `Default host: ` and then `cfg.default_host_tuple()`,
and `toolchain_remove` in the same file resolves every name it is given with `cfg.default_host_tuple()`
before `Toolchain::ensure_removed`,
so the tuple `show` prints is the tuple `uninstall` resolves with.
`src/dist/mod.rs`,
`ParsedToolchainDesc`'s regex,
reads `<channel>[-<date>][-<target>]` where the target after a hyphen is one character or more,
`PartialToolchainDesc::resolve` fills every part a name leaves out from that host tuple
(`host.arch`,
`host.os`,
`host.env`),
and `ToolchainDesc`'s `Display` writes the resolved name back.
`src/dist/target_tuple.rs`,
`PartialTargetTuple::new`,
accepts a tuple only when each of its parts is a name from `src/dist/target_tuple/known.rs`.
`src/config.rs`,
`list_toolchains`,
collects the names of the directories under `toolchains/` that parse as a toolchain name,
and `src/cli/common.rs`,
`list_toolchains`,
prints `toolchain.to_string()` with ` (active, default)`,
` (default)` or ` (active)` after it.

### H1: a locked registration is a lock that could not be read

Held,
and fixed.
The red,
on this round's build before its changes,
on the state the wrapper's own design leaves
(a slot folder holding only the `.git` file git wrote,
its registration locked,
no `toolchain.lock.json`):
`list` ended 1 with `leftover  would remove` for both stale installs,
`prune --managers` removed both,
`prune --toolchain` deleted the cargo version folder only that lock names,
and `list` then ended 0 with the installs gone.
The same in the state where the slot is an empty directory and the registration is locked.
The mechanism:
`git worktree list --porcelain` prints `locked <reason>` and never `prunable` for a locked entry
(a probe of git 2.56.1 in this round printed exactly that in every locked state,
including the slot holding only the `.git` file and the slot whose directory is gone),
so the state the alpha.26 round fixed never covered it:
that round saw a prunable entry whose directory stands,
and a locked registration is never prunable.
A lock file that is not there was read as one that names nothing.
`ListedWorktree` now carries `locked`,
and a locked entry whose lock file is not there is carried as a lock the run could not read:
every install it would have judged stays,
and its line names both readings and the remedy for a locked entry.
Green,
with the same fixtures:
`list` and `prune --managers --dry-run` end 0 and say
`left the pnpm package foo 1.0.0 alone: the lock <the clone's lock> is behind the worktree <the slot>, which git lists as locked and whose toolchain.lock.json is not there (a managed clone that is not mounted keeps only the `.git` file git wrote in its slot, and a worktree a person emptied keeps nothing), so it cannot be read, so nothing it might still ask for is removed; mount that disk if the worktree is on one, or run `git worktree unlock <the slot>` and then `git worktree remove <the slot>` if it is gone`,
the real `prune --managers` removes nothing,
the real `prune --toolchain` refuses with the same words and `nothing was deleted`,
and the installs and the cargo version folder stand.
Controls,
each run with both arms:
a healthy registered worktree keeps everything;
a locked entry whose directory is gone keeps everything and names unlock-and-remove;
an unlocked entry whose directory stands and is empty keeps everything and names the two readings it cannot tell apart;
the unlocked empty directory after `git worktree prune` removes what nothing names,
which is the recorded design.

### What tells an unmounted clone from a worktree a person emptied on purpose

The registration's own lock,
which git prints.
A managed clone that is not mounted is a registration the wrapper locks from its first moment and keeps locked through
unmounts,
and its lock file lives inside the clone,
so the slot holds the `.git` file git wrote and nothing else.
A worktree a person emptied is not locked,
and git marks its entry prunable because the `.git` file the entry points at is gone.
So the two states that a person cannot tell apart by looking at the directory are told apart here by the flag:
a locked registration whose lock file is not there keeps what its lock may name,
and an unlocked prunable registration whose directory stands keeps it too,
because an unmounted disk that is not a managed clone looks exactly like a worktree a person emptied.
Where nothing tells them apart,
the installs stay:
that is the rule the alpha.26 round wrote for the unlocked state,
and this round wrote it for the locked one.

### M1: a channel is checked by the toolchain it resolves to on this host

Held,
and fixed.
The red,
on this round's build before its changes,
in three variants and with three controls:
a bare `nightly` beside `nightly-x86_64-unknown-linux-musl`,
`1.80.0` beside `1.80.0-aarch64-unknown-linux-gnu`,
and `stable` whose host toolchain a person had already removed beside `stable-x86_64-unknown-linux-musl`:
the first `install` ran `rustup toolchain uninstall nightly`,
which took only the host directory,
then ended 1 with
`exited 0 for the rustup toolchain nightly (installed for the row rust), but rustup still lists it at nightly`,
and the second `install` ended 1 again.
Green after the change:
all three end 0 on both runs,
the sibling toolchain stays installed,
and the third leaves `forgot the record of the rustup toolchain stable (it was installed for the row rust): rustup no longer lists it`,
which is true of the toolchain that row installed.
The controls keep their answers:
the bare `nightly` beside a dated nightly ends 0 and removes the host toolchain,
a custom-named neighbour (`nightly-mytoolchain`,
`nightly-a-b-c`,
`stable-x86_64-foo`) ends 0,
and the bare `nightly` alone ends 0.
The mechanism:
`the_rustup_answer` asked whether any listing row's channel text was the entry's channel,
and a row of another target has the same channel text;
`rustup toolchain uninstall <channel>` resolves the name against the host,
so it never removes the sibling,
and the read-back found the sibling and failed the row.
Now,
once the listing has answered,
the run asks `rustup show` for the default host tuple (with `RUSTUP_AUTO_INSTALL=0`,
as every rustup question here is asked),
resolves the entry's channel with it,
and answers `listed` only when the listing holds that directory name.
What it costs:
one more `rustup show` per rustup entry this run judges,
and a `rustup show` whose first line this release cannot read falls back to the channel text alone,
which is the answer every release before this one gave.

The matrix the read built,
run again with both arms:
123 pairs of one recorded channel and one listing row,
each in an account of its own,
with the oracle being the directory `rustup toolchain uninstall <channel>` resolves to on this host.
The build before this round read the row as rustup does in 79 pairs and this round's build in 122;
43 pairs were wrong before and are right now,
40 of them a row of another target of the channel (eight target shapes in four channels) or a channel with a bare
trailing hyphen,
and 3 a name that resolves to the toolchain it spells (L2).
No pair is right before and wrong now,
and in no pair does this round say listed while `rustup` would not remove the row and `install` end 1.
The one pair that reads as absent in both arms is a dated nightly's own row,
forgotten for `cargo-shadow lean` by design before any manager is asked.

### L1: the remedy names commands that work where it is printed

Held,
and fixed.
The red,
on this round's build before its changes:
the line for a lock that is not JSON ended
`put the committed copy back with `git restore -- toolchain.lock.json` in that checkout`,
and in a worktree in the middle of a merge git refused it
(`error: path 'toolchain.lock.json' is unmerged`,
exit 1),
while for the machine-wide lock the same words pointed at a folder that is no repository
(`fatal: not a git repository`,
exit 128).
Green after the change:
the line ends
`finish the merge and commit it, or abort it with `git merge --abort`, or put the committed copy back with `git checkout HEAD -- <the lock>` where that checkout is; the machine-wide lock, which is in no checkout, is put back from the copy you keep of it`,
and both commands were run where the line says:
`git merge --abort` in that worktree ended 0 and the lock was read again
(`left the pnpm package foo 1.0.0 alone: the lock <the lock> still names it`),
and `git checkout HEAD -- toolchain.lock.json` in a second account with the same conflict ended 0,
left `git status --short` empty,
and the lock was read again.
What it costs:
the sentence is longer,
and a lock outside a checkout still needs its owner to keep a copy of it.

### L2: a channel spelled with the host's own target is the toolchain that row installed

Held,
and fixed by M1's resolution,
which is why the read put it here.
The red,
on this round's build before its changes:
a recorded `1.80.0-x86_64-unknown-linux-gnu` whose row left was forgotten with
`forgot the record of the rustup toolchain 1.80.0-x86_64-unknown-linux-gnu (it was installed for the row rust): rustup no longer lists it`,
while the toolchain stood installed.
Green after the change:
the same account removes it with
`removed the rustup toolchain 1.80.0-x86_64-unknown-linux-gnu (it was installed for the row rust, which no row of the lock declares any more)`.
The mechanism:
the row's channel text was compared with the entry's package,
and a name spelled with the host's own triple has that triple as its channel text's target,
so it matched no entry;
resolving the name with the host tuple gives the name itself,
because `PartialToolchainDesc::resolve` fills only the parts the name leaves out.

### L3: a channel needs the hyphen and a target rustup would read

Held,
and fixed.
The red,
on this round's build before its changes:
`1.80.0linux`,
`1.80.0x86_64-unknown-linux-gnu`,
`1.80.0-beta.1linux`,
`nightly-`,
`stable-` and `1.80.0-` were each read as the channel before the text,
so a custom toolchain named that way kept the channel's toolchain looking installed and `install` ended 1 on every run.
Green after the change:
each of them reads as no channel at all,
which is what rustup reads,
because `ParsedToolchainDesc`'s pattern needs the hyphen before the date or the target and one character or more after it.
The controls keep their answers:
`1.80.0-x86_64-unknown-linux-gnu`,
`nightly-x86_64-unknown-linux-gnu` and `nightly-2026-11-16-x86_64-unknown-linux-gnu` are still their channels' toolchains.

### L4: two locks that spell one toolchain two ways name one toolchain

Held,
and fixed.
The red,
on this round's build before its changes:
a checkout that recorded `stable` removed the toolchain
(`removed the rustup toolchain stable (...)`) while another registered worktree's lock named `stable-gnu`,
and again while it named `stable-x86_64-unknown-linux-gnu`;
and a checkout that recorded `1.80.0` removed it while another lock named `1.80.0-x86_64-unknown-linux-gnu`.
Green after the change:
each of those keeps the toolchain with
`left the rustup toolchain stable alone: the lock <the other lock> still names it (it was installed for the row rust)`.
The control keeps its answer:
`1.80.0` against `1.80` are two directories,
so the toolchain is removed as it was.
The mechanism:
a lock's rustup channel is now stored,
and an entry's channel looked up,
by the directory rustup resolves the name to with the host tuple,
which is the same key M1 answers with.
What it costs:
the host tuple is asked only when this run judges a rustup entry that is not a dated nightly,
so a dated nightly keeps the recorded design that `cargo-shadow lean` owns its retirement without this tool asking
rustup about it,
and a run that only judges pnpm or uv entries asks nothing.

### L5: an extra or a version in a uv packageId is answered from the record, not fixed

Both held as the read found it,
and answered from the rule that decided it:
a uv tool is compared by the name uv itself uses (`README.md`,
the bullet on the known locks,
which the alpha.26 round wrote for its M2),
and uv's `normalize` refuses `foo-bar[baz]` and `foo-bar==2.0.0` outright,
so neither is a name a uv tool is filed under.
This round ran a row whose own checkout spells its packageId that way:
`install` ended 1 and recorded nothing,
with the tool present under the name uv had filed it,
so no lock this tool wrote can hold such a text,
and the removal the read built removes the tool only for a hand-written lock that no run could have installed.
What it costs:
a hand-written lock that names a requirement instead of a name still loses the tool its early text names;
the alternative is to read extras and specifiers out of a packageId,
which would claim an install this tool never made and make `install` accept a row it refuses today.

### L6: a lock file that is there is read, and the refusal that stays is recorded

Held,
and fixed in the part that was false,
recorded in the part that was intended.
The red,
on this round's build before its changes,
on a worktree whose `.git` file was gone and whose `toolchain.lock.json` stood:
the entry is prunable,
and both the entry's line and `prune --toolchain` said the lock
`is behind the worktree <the worktree>, which git lists and marks prunable ... so it cannot be read`,
while the file was there and readable;
`prune --toolchain --dry-run` ended 1 where the release before ended 0,
and the real `prune --toolchain` deleted nothing.
Green after the change:
a lock file that is there is handed to the reader whatever state git marks the entry in,
so the same state says
`left the pnpm package foo 1.0.0 alone: the lock <the lock> still names it (it was installed for the row npm:foo)`,
and `prune --toolchain --dry-run` ends 0 with `nothing to delete`.
What stays,
and is recorded here for the first time:
`prune --toolchain` refuses,
with `nothing was deleted`,
for every state whose lock cannot be read,
which now includes a locked registration whose lock file is not there and an unlocked prunable entry whose
directory stands.
The release before deleted the cargo version folder on the silence of an empty mount point;
that was the behaviour the alpha.26 round wrote away for the manager retirement and did not say it had for
`prune --toolchain`.
The reason it refuses is the one the whole file is about:
a lock read as naming nothing is a lock that protects nothing,
and this command deletes directories,
so a person at a terminal is told which state to repair rather than having versions deleted on a directory that is
there with no lock in it.
What it costs:
a worktree a person emptied on purpose keeps its cargo version folders until `git worktree prune` clears the entry,
and then the next run removes what nothing names.

### L7: the record no longer claims a README change that is not there

Held,
and answered in the record rather than in the README.
The read found the paragraph above the alpha.26 section's L4 saying "the README now says so in the same place",
where the README holds no such change:
the diff of `ea62e3434a..997efdbf10` has no line about the two states in that passage,
and neither does the list of passages that round changed.
That paragraph now says what is true:
both states are named in the README where they were named before that round,
in the bullet on a removal the manager refuses and the bullet on a record this release cannot read.
No behaviour changed for this finding.

### L8: the alpha.26 section's "first shipped" line now names the release that shipped it

Held,
and answered in the record.
At the release commit the alpha.26 section still said its changes first ship in "the release the owner makes next,
which is not published".
`0.2.7-alpha.27`'s release commit `997efdbf10` carries all three of that round's changes
(they are ancestors of it),
so that line now names `0.2.7-alpha.27` and its release commit,
and says what the stale reading was.
The check `README.md` prescribes is a reading of this file,
so it can pass now,
and this round's own section carries the same shape:
it names the release the owner makes next,
and that release's commit must bring it up to date.

### Changes no record accounts for, answered

The read's last section named three changes the alpha.26 round's record did not account for.
Each is answered here.

- `prune --toolchain` refusing for a prunable entry whose directory stands:
  answered in L6 above,
  with the false part fixed and the intended part recorded.
- The visible effect of the `uv_key` change in `observe/what_a_program_prints.rs`:
  a row whose uv package is spelled with a capital,
  an underscore or a dot now installs where the release before ended 1
  with "`uv tool list` then reports Foo_Bar absent".
  That is the half of the alpha.26 round's M2 that its record did not announce,
  and it is announced here:
  uv's own name rule is the one comparison every uv name in this crate goes through,
  and the observer that reads `uv tool list` asks by it,
  so the route that verifies a uv install and the retirement that asks about it agree.
  This round ran the alpha.27 arm of that row with the spellings `Foo_Bar` and `foo.bar`:
  `install` ended 0,
  the record kept the row's own spelling,
  and `uv tool state` held the tool under the name uv files it by.
  The alpha.26 arm is the read's own observation,
  and this round did not re-run that release.
  It is a good change with no repair behind it.
- Nothing else:
  `Cargo.toml` and `Cargo.lock` changed by the version alone in that release,
  so no dependency moved.

### The README's passages this round changed

- A rustup row's channel is resolved with the host tuple `rustup show` prints,
  which is the tuple `rustup toolchain uninstall` resolves with,
  so another target of the same channel is another toolchain,
  a row that spells the channel with the host's own triple is the toolchain it installed,
  and a name whose channel is not followed by a hyphen and a target is a custom name.
- A known lock's rustup channel is compared by the directory rustup resolves it to,
  so `stable`,
  `stable-gnu` and `stable-x86_64-unknown-linux-gnu` are one toolchain.
- A registered worktree git lists as locked and whose lock file is not there is a lock that could not be read,
  with its line and its two remedies,
  and the lock flag is named as what tells it from a worktree a person emptied.
- A lock file that is there is read whatever state git marks its entry in,
  and `prune --toolchain` refuses for the states whose lock cannot be read.
- The remedy for a lock that is not JSON names two commands that work while the path is unmerged,
  `git merge --abort` and `git checkout HEAD -- <the lock>`,
  says `git restore` is refused there,
  and says the machine-wide lock is in no checkout.

### The released binary against this round's build, on a healthy fixture

Both arms ran the same scenario in accounts of the same layout:
a checkout that installed `npm:foo` and `pipx:bar` through stand-ins,
a second registered worktree whose lock is readable and names everything,
then `install`,
`list`,
`prune --managers --dry-run` and `install` again.
Compared after normalising the account path and the binary label:
no difference at all,
in the lines printed or in the exit statuses.
The probe that shows the comparison can see a difference is the state H1 is about,
a locked registration whose slot holds only the `.git` file:
the released binary prints `leftover  would remove` for both installs,
ends `list` 1,
and removes both,
while this round's build keeps both,
names the clone's lock,
and ends `list` 0.
What this does not show:
any state the fixes were not written for,
and the verbs neither arm ran (`update`,
`outdated`,
`verify-archive` and the bare `prune`).

### What this round did not run

- A real `pnpm`,
  `uv`,
  `bin` or `cargo`,
  and no network from any build of the tool.
- An actual unmounted ZFS clone:
  the slot was a fixture directory holding what Git records of one (the `.git` file git wrote,
  the entry locked),
  and no ZFS command and no mount ran.
- The wrapper's own add that registers such a clone,
  read from `package/git-policy/cli/SPEC.md` and the planning document instead.
- The daily update,
  whose use of `install` as a hard step this round also took from the read.
- Windows and macOS.

## The alpha.28 read: a lock behind a dangling link keeps its installs, the printed remedy works where it is printed, and every finding fixed or answered (read written 2026-11-29T19:03:03-05:00)

First shipped:
none yet.
No published release carries what this section describes:
`0.2.7-alpha.28` is the release the pass read,
and every fix below is this round's own commit on the branch that carries this section,
with its red a test or a fixture run against this release's source.
When a release ships them this line names that release,
as every other section of this file does.

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.28` from 2026-11-29T18:21:38-05:00 to 19:03:03-05:00,
was another agent of the same vendor as the coordinating session,
so a second pass and not an independent review,
and named one Medium and five Lows.
Its folder expires a day after its last change,
so its findings are carried here in its own words,
and this round's red and green stand beside them,
on fixtures of a throwaway `HOME`,
`XDG_CACHE_HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
a fixture repository whose `git` had its own `HOME` and `XDG_RUNTIME_DIR`,
stand-in managers,
one real `rustup 1.29.3` in a throwaway `RUSTUP_HOME`,
one process per run in its own capped scope,
and no real package manager and no network.
The released `0.2.7-alpha.28` archive was downloaded from its GitHub release,
checked against its release's `sha256sums.txt`,
and used for the red arm and for the comparison below.
The red of a test is the same test against this release's source,
committed before the fix
(`6f6f0f50f8`).

### What the read found, in its own words

Medium 1,
Low 5.
The read's own list follows,
copied as it stands,
so the backticks and the line breaks in it are the read's.

```text
- M1 (Medium): a lock behind a symbolic link whose target is missing is read as naming nothing, so `install`, the real
  `prune --managers` and the real `prune --toolchain` remove what that lock names, locked registration or not. Code comment
  `worktrees.rs:195-205` says the opposite. Not a regression. Evidence `s31-link-locked-missing-a28.txt`,
  `s31-link-unlocked-missing-a28.txt`, controls `s31-link-locked-present-a28.txt`, `s31-link-unlocked-present-a28.txt`.
- L1 (Low): the remedy the new line prints (`git worktree unlock P` then `git worktree remove P`) is refused by git at its second
  command in four of the five locked states built (the stub, the SPEC's own slot and the emptied mount point are the states the line is for; the fourth,
  a healthy locked worktree, is refused partly because my fixture's worktree is dirty), and works only when the directory is gone. Evidence `s28-remedy-stub_only_locked.txt`,
  `s28-remedy-designed_clone_locked.txt`, `s28-remedy-empty_locked.txt`, `s28-remedy-gone_locked.txt`, `s28-remedy-healthy_locked_no_lock.txt`.
- L2 (Low): a healthy worktree a person locked whose commit holds no `toolchain.lock.json` is kept for good, `prune --toolchain` refuses on
  every run, and the line describes it as unmounted or emptied. alpha.27 removed what it named, by the recorded design. Evidence
  `s20-probe-gitthere_nolock_locked-a28.txt`, `-a27.txt`, `s20-real-gitthere_nolock_locked-a28.txt`.
- L3 (Low): the host tuple is one unchecked input. Unreadable (`show` fails, fails late, prints no first line), `install` falls back to
  alpha.27 without a word: the M1 state ends 1 on every run and the L4 state removes a toolchain another lock names; README.md:2759 and
  :2880 state the matching unconditionally. A tuple that disagrees with the one `uninstall` uses (modelled; rustup's source rules it out)
  removes the toolchain another lock names and ends 1. Evidence `s30-summary-a28.txt`, `s30-summary-a27.txt`, `s30b-summary-a28.txt`.
- L4 (Low): the reader's resolution differs from rustup's `PartialToolchainDesc::resolve` in two small ways: it fills the env from the host
  when the name already names an os, and it has no `1.0` to `1.8` to `x.y.0` rewrite. Evidence `s26-one-rustup-toolchain-two-spellings-a28.txt`,
  `s21-summary-counts.txt`.
- L5 (Low): the README and the record say the host tuple costs "one more question" per row; the stand-in's call log shows one `rustup show`
  per run that judges any non-dated rustup entry (even when every such entry is kept by a lock), one more per entry asked, one more per
  removal read-back, and `list` and `prune --managers --dry-run` run them too. Not timed (no real rustup). Evidence `rustup-show-calls-per-verb.txt`.
```

### M1: a lock that is there and cannot be read through keeps what it may name

Held,
and fixed.
The mechanism:
`worktrees.rs` hands any lock path `symlink_metadata` sees to the reader,
and the reader went on past a `read_to_string` that said "no such file",
which is the answer an absent lock gives and also the answer a lock behind a symbolic link whose target is
missing gives.
So the link read as a lock that names nothing.
A lock that is there may name any install,
so it is now a state the reader names:
the retirement keeps every entry it would have judged and its line names the file and why,
and `prune --toolchain` refuses rather than deleting on that silence,
which is what its own sentence already promised.

Red,
on this release's source,
both registrations,
with the read's control:
the fixture's other worktree (`wt-x`) holds a lock naming `foo`,
`bar` and `cargo/ripgrep` 14.0.0,
`main`'s lock drops `foo` and `bar`,
and `wt-x`'s `toolchain.lock.json` is a symbolic link into a folder that is gone.
`list` ended 1 with `would remove` both installs,
`prune --managers --dry-run` said the same,
`prune --toolchain --dry-run` said `would delete …/cargo/ripgrep/14.0.0`,
the real `prune --managers` removed both packages,
the real `prune --toolchain` deleted the version folder,
and nothing stood afterwards
(`a_lock_behind_a_link_whose_target_is_missing_keeps_every_install_and_names_why` and
`a_lock_that_is_a_link_whose_target_is_missing_refuses_the_prune_and_deletes_nothing` failed on this release's source).
The control is the same link with its target in place:
the lock's bytes are read,
they name nothing,
and the version folder goes,
which is the lock's own answer rather than the link's.

Green,
with the same fixture and the shipped binary:
`list` and `prune --managers --dry-run` end 0 with
``left the pnpm package foo 1.0.0 alone: the lock /x/wt/toolchain.lock.json is a symbolic link whose target is not there, so the lock it points at cannot be read (No such file or directory (os error 2)), so nothing it might still ask for is removed; check where the link points and put its target back, or replace the link with the lock itself``,
the real `prune --managers` removes nothing,
the real `prune --toolchain` refuses with the same words and `nothing was deleted`,
and the installs and the version folder stand.
Both registrations (locked and unlocked) remove nothing now,
and the other four shapes the read did not build are the same state:
a link whose target is there and cannot be read (`permission denied`),
a link to a directory (`is a directory`),
a link that points at itself (`too many levels of symbolic links`),
and a link through a folder this account cannot search.
Each keeps everything in the fixture,
and each of the six shapes was run on both binaries
(`s42-<shape>-<registration>-<arm>.txt`).

### L1: the remedy names the command git accepts in the state it is printed for

Held,
and fixed.
The line used to end `git worktree unlock P` and then `git worktree remove P` in every locked state,
and git refuses the second command in three of the four,
as the read found.
The commands were run as printed,
with plain `git` (which on this repository's own machines is the policy wrapper,
`monochromatic-git-policy-cli 0.6.1-alpha.55`) and with `/usr/bin/git`,
from the main checkout of a fixture,
and both git spellings answered the same:

- a slot holding only the `.git` file:
  `git worktree unlock P` exits 0;
  `git worktree remove P` exits 128 with `contains modified or untracked files, use --force to delete it`;
  `git worktree remove --force P` exits 0 and drops the registration and the directory.
- an emptied mount point (the directory is there and holds nothing):
  `git worktree unlock P` exits 0 and the entry becomes `prunable`;
  `git worktree remove P` exits 128 with `validation failed, cannot remove working tree: 'P/.git' does not exist`;
  `git worktree remove --force P` and `git worktree remove -f -f P` are refused with the same words;
  `git worktree prune` exits 0,
  drops the registration,
  and leaves the directory.
- the directory gone:
  `git worktree unlock P` exits 0 and `git worktree remove P` exits 0.
- a checkout whose files are there:
  `git worktree unlock P` exits 0 and ends the keep.

So the line now names,
per state,
`git worktree remove --force P` for the slot that holds only the `.git` file,
`git worktree prune` after the unlock for an emptied mount point,
and the unlock alone where the worktree's files are there.
The three commands were then run exactly as the shipped binary prints them,
taken from its own line,
and each ended the keep:
after the slot's pair the registration is gone and the next `install` removed both installs;
after the mount point's pair the registration is gone and the next `install` removed both;
after the checkout's single unlock the next `install` removed both
(`s43-<state>.txt`).
`git worktree unlock` alone ends the keep even where a registration lingers,
which is why the line says so rather than leaving a person with a half-applied pair.

### L2: a locked worktree whose files are there is not an unmounted disk

Held,
and fixed,
by telling the three locked states apart from what the tool already reads.
The read named the state exactly:
a worktree a person locked whose commit holds no `toolchain.lock.json`,
whose files are all there,
was described as a disk that is not mounted or a worktree that was emptied,
was kept for good,
and made `prune --toolchain` refuse on every run;
the release before removed what it named,
by the recorded design for a worktree that is not locked.

What decides it:
the names inside the slot.
A managed clone that is not mounted keeps the `.git` file git wrote and nothing else;
a mount point whose disk is not there holds nothing;
and a worktree a person locked holds the files its commit tracks.
So a locked slot holding only `.git` or nothing keeps what the lock may name,
and a slot holding the worktree's own files keeps too:
every one of the three answers the same "no `toolchain.lock.json`" for a lock that may name any install,
so all three are a lock this run could not read.
The line for each state says which one it met and what ends the keep,
and the third state's is:
``its files are there and its commit holds no `toolchain.lock.json`, which is what a worktree a person locked on an older commit looks like``,
with `git worktree unlock P` as its remedy.
Red:
`the_remedy_a_locked_slot_prints_is_the_one_git_accepts_in_that_state` failed on this release's source in that state;
green:
it passes,
and `install` then removed both stale installs in the fixture
(`s44-summary-worktree-states-both-arms.txt`,
the `gitthere_nolock_locked` row of it,
where `foo` and `bar` and the cargo version stand in both arms,
`prune --toolchain` refuses in both,
and only `git worktree unlock <the worktree>` ends the keep).
What the taken way costs:
the keep stands until a person runs `git worktree unlock <the worktree>`,
and until then `prune --toolchain` refuses and the installs that worktree's lock may name stay,
which is a leftover install rather than a lost one;
a worktree whose commit is empty of files is read as a clone that is not mounted,
and it keeps.

That paragraph described the release's design wrongly until the round of the second-pass read of `0.2.7-alpha.29`:
it said a locked worktree on a commit with no lock file *loses* the installs a lock nobody can read might name,
by its own files saying the commit names nothing,
and that is the design no release has.
A locked registration takes the same branch in the code whatever its slot holds,
the branch that keeps what the lock may name,
and this round ran `gitthere_nolock_locked` on the released binary and on its own build to show it.
`foo` and `bar` stand in both arms,
`prune --toolchain` refuses with exit 1 in both,
and `git worktree unlock <the worktree>` is the only command that ends the keep,
which the line names.
The three sentences above are the correction,
and it is F9 of the read of `0.2.7-alpha.29`.

### L3: the host tuple is one input, it says so when it could not be read, and a caller's colour cannot change it

Held,
and fixed in three parts.

One line when the tuple could not be read:
the answer is now a value that carries its own words,
and a run that needed the tuple and did not get it prints
``compared every rustup row by its channel text alone, because the host tuple `rustup toolchain uninstall` resolves a channel with could not be read: rustup exited with status 1: …``
once,
before the entries it judged,
in `list`,
`install` and `prune --managers`.
Red:
`a_host_tuple_that_cannot_be_read_is_one_line_and_the_run_falls_back_to_the_channel_text`
failed against this release's source for both a `show` that fails and one that prints no `Default host: ` line.
Green:
the two shapes end with that line and the channel-text fallback the releases before made.

The README says the fallback where it says the matching,
in the passage under "A manager that cannot be asked keeps its entry".

A caller's colour cannot change what the tool reads.
From rustup's own source at tag `1.29.3`:
`src/process.rs:224-231`,
`color_choice`,
answers `ColorChoice::Always` when `RUSTUP_TERM_COLOR` is `always`
and `Never` for `never` or for a pipe with nothing set;
`src/cli/rustup_mode.rs:1196-1200`,
`show`,
writes `{HEADER}Default host: {HEADER:#}{}`,
so a style escape stands before `Default host: `;
`src/cli/common.rs:357-360`,
`print_toolchain`,
writes `{toolchain}{CONTEXT}{status_str}{CONTEXT:#}{toolchain_path}`,
so a style escape follows the name even when the status is empty.
A real `rustup 1.29.3` in a throwaway `RUSTUP_HOME` printed,
in a pipe:
`Default host: x86_64-unknown-linux-gnu` and `nightly-x86_64-unknown-linux-gnu` with the variable unset or `never`,
and with `always` a first line beginning `ESC[1mESC[92mDefault host: ESC[0m`
and a listing row `nightly-x86_64-unknown-linux-gnu ESC[1mESC[94mESC[0m`
(`probe.sh` and `probe2.sh` in this round's `keep/`,
run against `rustup 1.29.3 (2026-11-11)`).
So every `rustup` question this crate asks now carries `RUSTUP_TERM_COLOR=never` beside `RUSTUP_AUTO_INSTALL=0`,
and the caller's own setting reaches nothing.
Red:
`a_callers_colour_choice_never_reaches_the_rustup_a_run_reads` failed against this release's source,
which carried only `RUSTUP_AUTO_INSTALL`;
green:
both `show` and `toolchain list` carry the two variables.
In the fixture,
a caller's `RUSTUP_TERM_COLOR=always` leaves this round's build reading every row it read without it,
while the release forgets every judged rustup record under the words `rustup no longer lists it`
(`s30-summary-a28.txt` against `s30-summary-mine.txt`,
the `color` rows).

### L4: rustup's own resolution, one rule at a time

Held,
and all three followed rustup's source at tag `1.29.3`.

The environment is filled from the host only when the name names no operating system:
`src/dist/mod.rs:230-236`,
`PartialToolchainDesc::resolve`,
is `if self.target.os.is_some() { self.target.env } else { self.target.env.or(host_env) }`.
A real rustup resolved `stable-linux` to `stable-x86_64-linux`
and `stable-unknown-linux` to `stable-x86_64-unknown-linux`,
and `stable` and `stable-gnu` to `stable-x86_64-unknown-linux-gnu`
(`rustup which --toolchain <name> rustc` in a throwaway `RUSTUP_HOME`).
The reader followed the other rule and kept `stable` for a lock spelling `stable-unknown-linux`,
which is a toolchain rustup never installs.
Red:
`a_name_that_names_an_operating_system_keeps_the_tuple_it_names` failed against this release's source;
green:
it passes,
and in the fixture a lock spelling `stable-unknown-linux` now leaves `stable`'s toolchain to be removed as it should,
while a lock spelling `stable-gnu` still keeps it
(`s46-summary-a28.txt` against `s46-summary-mine.txt`).

The two-part versions `1.0` to `1.8` are settled on `x.y.0`:
`src/dist/mod.rs:166-179`,
`ParsedToolchainDesc::from_str`,
rewrites exactly those nine channel texts before `Channel::from_str`.
A real rustup resolved `1.8` to `1.8.0-x86_64-unknown-linux-gnu`.
Red:
`the_two_part_versions_one_point_zero_to_one_point_eight_are_the_channels_rustup_settles_on` failed;
green:
it passes,
and a lock naming `1.8` beside a row recorded as `1.8.0` no longer removes what the lock names
(`s46-summary-a28.txt` against `s46-summary-mine.txt`).

The beta suffix with a leading zero is answered rather than fixed,
because the read's reading of it was the pattern alone:
`src/dist/mod.rs:155` accepts `-beta(?:\.[0-9]{1,2})?`,
and the channel text that matches goes to `Channel::from_str`,
which hands the part after the hyphen to `semver::Prerelease` (`src/dist/mod.rs:446-453`,
`PartialVersion::from_str`),
and semver refuses a numeric prerelease identifier with a leading zero.
A real rustup answered `1.80.0-beta.01` as a custom name
(``error: toolchain '1.80.0-beta.01' is not installed``),
while `1.80.0-beta.1` resolved to `1.80.0-beta.1-x86_64-unknown-linux-gnu`.
So this crate refuses it and so does rustup,
and the control `a_beta_tag_rustup_refuses_is_no_channel_of_this_tool_either` passes on both.

### L5: one question answers a run

Held,
and fixed.
The record and the README said the host tuple costs "one more question" per row;
the release asked `rustup show` once per run that judges a non-dated rustup entry,
once more per entry it asks the manager about,
and once more per removal's read-back,
and `list` and `prune --managers --dry-run` asked too.
Measured on the release:
a removing `install` for one stale bare rustup entry made this sequence:
`show`,
`toolchain list`,
`show`,
`uninstall`,
`toolchain list`,
and `show` once more (`shows 3`),
and the fixture's call log carries the six calls.
Now the answer is kept on the run's `Host` and every caller reuses it:
the same removing `install` makes one `show` and no more,
and its own `[manager calls]` line carries one `rustup show`,
the plan's `rustup toolchain list`,
the `rustup toolchain uninstall`,
and the read-back's `rustup toolchain list`,
with no second `show` between them
(`s30-summary-mine.txt`,
every row `shows 1`,
against `s30-summary-a28.txt`,
`shows 2` and `shows 3`;
the two call logs are `s30-control-bare-alone-ok-mine.txt` and `s30-control-bare-alone-ok-a28.txt`,
and `check-the-quotations.sh` compares them).
What it costs as the code has it now,
which the README says:
one `rustup show` per run that judges a rustup entry that is not a dated nightly,
and none for a run that judges only pnpm or uv entries or only a dated nightly.

### The read's "Changes no record accounts for", answered

The read's last item named three changes this release's record did not account for.
Each is answered here.

- `list` and `prune --managers --dry-run` run `rustup show` too:
  that is L5 above.
  They now run it once,
  and only when they judge a rustup entry that is not a dated nightly,
  and the README says so where it says what the question costs.
- A dated nightly is keyed by the directory it resolves to when the same run judges any non-dated rustup entry,
  and by its own text when it does not,
  so the same entry is described another way in the two runs:
  the read measured it
  (`s35-dated-alone.txt` against `s35-dated-and-stable.txt`).
  It stays as it is,
  and this is why:
  a dated nightly is never removed here,
  so the only difference is whether its record entry stays or is forgotten for `cargo-shadow lean`,
  and both runs leave the toolchain on the machine.
  Removing the difference would mean asking `rustup show` on every run of a lock whose only rustup row is a
  dated nightly,
  which is this repository's own lock,
  and paying that question on the daily update to change a sentence about an install that stays either way.
- `the_rustup_answer`'s doc said an entry with a custom name is compared by its own text,
  and the code never compares a listing name with it,
  so such an entry is always absent.
  The doc now says what the code does:
  a custom name resolves to no directory and no listing row stands for it,
  so the entry is one the manager does not list,
  and the record entry is forgotten while the toolchain stays.
  No lock row can carry one,
  because `rustup toolchain install` refuses a custom name,
  so nothing about an install changes.

### The sentences the read checked

- README:
  "git marks no locked entry prunable at all" stays as it was,
  and this round's fixtures print `locked` and never `prunable` for a locked entry in all eleven locked states.
  - README:
    "`prune --toolchain` deletes version directories,
    so it refuses for each of the states whose lock
  cannot be read rather than deleting on their silence" was false for the link state,
  rather than deleting on their silence" was false for the link state,
  and it is true now that the link state is one of those states (M1).
- README:
  the sentence that the line names the remedy for a locked entry was false in three of the four states,
  and the passage now names the three commands and the state each one clears (L1,
  L2).
- README:
  "the row costs one more question" was understated and is now the run's one question (L5).
- README:
  "A row's channel is therefore matched by the toolchain that channel resolves to on this machine" and the same
  claim in the known-locks passage hold only when `rustup show` answers,
  and both passages now say what the run does when it does not (L3).

### The README's passages this round changed

- The locked-registration passage says the three shapes of a locked slot,
  what the line says about each,
  and the command that ends each keep,
  including why the slot holding only the `.git` file needs `--force`.
- The same passage says a lock file that is there and cannot be read through is a lock the run could not read,
  names the four shapes and gives the line for it.
- The rustup-row passage says the host tuple is one question per run,
  when it is asked,
  what a run prints when it could not read it,
  that every question carries `RUSTUP_TERM_COLOR=never` and `RUSTUP_AUTO_INSTALL=0`,
  and the two rules of rustup's own resolution the reader now follows:
  ``1.0`` to ``1.8`` settled on ``x.y.0``,
  and an environment that is not filled in for a name that names an operating system,
  with the beta suffix rustup itself refuses.

### The released binary against this round's build, on a healthy fixture

Both arms ran the same scenario in accounts of the same layout:
a checkout whose lock holds a dated nightly row and every other row,
a second readable worktree,
a machine-wide plan,
then `--version`,
every subcommand's help in both spellings,
`install`,
`list`,
`prune --managers --dry-run`,
`prune --toolchain --dry-run`,
`bin`,
`install` again,
`list` again,
the machine-wide `install`,
`list` and `prune --managers --dry-run`,
a moved version and a moved dated nightly,
and a dropped row beside a readable worktree.
After normalising the account path,
the version and the binary label,
no line differs and no exit status differs (`[diff exit 0]`).
The comparison is shown able to see a difference:
the same two transcripts before normalising differ in 122 lines,
and the same scenario with a lock behind a dangling link differs in the lines,
the exit of `list` and the installs
that stand afterwards
(`s47-healthy-diff-the-release-against-this-round.txt` and `s47-the-probe-sees-a-difference.txt`).

### What each arm removes, state by state

The twenty worktree states of the read were run on both binaries,
each in probe mode (`list`,
both dry runs,
`install`) and in real mode (both prunes without `--dry-run`),
with a fresh account per state and arm
(`s44-summary-worktree-states-both-arms.txt`).
The two arms remove the same installs in every state but two,
and neither of those two is a removal this round added:

- the two link states (a lock behind a dangling link,
  locked and unlocked):
  the release removes `foo`,
  `bar` and `cargo/ripgrep` 14.0.0 and its `prune --toolchain` ends 0;
  this round's build removes nothing and its `prune --toolchain` refuses with the line M1 describes.
- every other state removes the same set in both arms,
  including the four that remove nothing (`healthy`,
  `healthy_locked`,
  `gitfilegone_lockthere`,
  and its locked variant,
  `gitfiledangling`) and the six whose `prune --toolchain` refuses in both.
This round's build adds no removal anywhere in those states.
The one removal it adds anywhere in this round's fixtures is a record's line rather than an install:
a lock file that is there and cannot be read through no longer lets a removal happen,
and the count of installs kept by a lock that could not be read goes up by one per kept install.

### What this round did not run

- A real `pnpm`,
  `uv`,
  `cargo` or `bin`:
  the stand-ins of the read were used for them,
  and every install and removal in the fixtures went through a stand-in.
- A real unmounted ZFS clone and the wrapper's own add:
  the slot was a fixture directory holding what Git records of one,
  and the SPEC's add was built with git's own `worktree add --no-checkout --lock --reason`.
- A real `git` older than 2.56.1,
  and a git config that changes `worktree list`.
- `update`,
  `outdated` and `verify-archive`:
  their routes need the network,
  and this round ran no network route.
- The daily update itself,
  whose use of `install` is read from its own plan.
- Windows and macOS.

## The alpha.29 read: a lock behind a folder that cannot be reached and a host tuple that cannot be read remove nothing (read written 2026-11-30T11:03:51Z, this round answered it 2026-11-30T08:28:57-05:00)

First shipped:
`0.2.7-alpha.30`,
whose release commit is `44357ebd70` at 2026-11-30T23:03:24Z by `git log --format=%cI`,
and every fix below rides on `793e622d55`,
which `git merge-base --is-ancestor 793e622d55 44357ebd70` confirms is an ancestor of that commit.
`0.2.7-alpha.29` is the release the pass read.
This line said "none yet" until the second-pass read of `0.2.7-alpha.30` found it stale after the release,
which is its L-9,
answered in `doc/second-pass-read-of-0.2.7-alpha.30-of-2026-11-30.md`.

Status:
**unapproved and non-final**.
The pass read `0.2.7-alpha.29`.
It named no High and three Medium and seven Low.
Its own folder expires a day after its last change,
so this section carries what a reader needs from it.
This round ran the released binary and this branch's build in fixtures of a throwaway `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_CACHE_HOME`,
`XDG_STATE_HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`PNPM_HOME`,
`UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`,
each verb in its own capped scope,
with stand-in managers and no network.

### What the read found, in its own words

The read's own list,
copied as it stands:

```text
- F1 (Medium): the machine-wide lock behind a folder that cannot be reached (a dangling link in place of its folder, or the
  folder gone because its mount point is not mounted) is read as "not there", so `install`, `prune --managers` and
  `prune --toolchain` in a checkout remove what only that lock names. The same removal in `0.2.7-alpha.28`; the fix for the
  lock file itself (M1 of the alpha.28 read) does not reach one folder up. Not held on this machine today.
- F2 (Medium): when `rustup show` cannot be read the run compares rustup rows by channel text and removes a toolchain that
  another lock names under another spelling; the new notice line is printed after that removal. The alpha.28 read's L3 closed
  in its words and open in what it does. Not held on this machine today.
- F9 (Medium, a record that misleads): the package's record says the handling of a locked worktree whose files are there
  loses the installs a missing lock might name; the binary keeps them until `git worktree unlock`.
- F3 to F8 and F10 (Low): lines that misdescribe two states (one of them the state this machine holds today); the words for
  a link loop, a folder and a truncated lock; `prune --toolchain` without a checkout lock deletes in silence; undecodable
  record entries are erased on the next write; the old-copy cleanup reads one state the other way from the lock reader; the
  tests of the fix; one skipped record without a line.
```

### F1: the machine-wide lock's absence is a state, not a silence

Held,
and fixed.
What the read found:
the alpha.28 fix asked about the lock path itself
(`symlink_metadata(file).ok()?`),
and a folder above the lock that is a link to nothing,
or a mount point whose file system is away,
answers the same "no such file or directory" for a lock that may name any install.
A worktree's lock needs none of that question,
because `git worktree list` reports whether the entry is locked and whether its directory is there;
the machine-wide lock has no such witness,
so this round gave it one of the tool's own.

What decides it,
asked of the deepest folder above the lock that is there,
in this order:

1. A folder that is a symbolic link whose target is not there:
   the lock could not be read,
   and the line names the link and its target.
2. A folder this run cannot list,
   and a component above the lock that is a file:
   the lock could not be read,
   with the remedy for that state.
3. The kernel's mount table names that folder:
   a file system is mounted there now and holds no lock,
   so the lock names nothing.
4. The mount table could not be read,
   and the folder is inside this tool's own config area:
   the lock could not be read.
5. The record of the locks this tool has read or written cannot be read:
   the lock could not be read,
   and the line names the record.
6. That record names a lock at or below the folder:
   a lock was read there before,
   so the folder above it is a mount point whose file system is away or a folder a person removed,
   and the lock could not be read.
7. The folder is empty and inside this tool's own config area:
   a mount point whose file system is away leaves exactly that,
   so the lock could not be read,
   and the line names `mpm-shadow install --global` and the empty folder as the two ways out.

Anything else is the state before anyone ran `--global`,
and the lock names nothing.

The order changed on the branch that answers L-6 of the read of `0.2.7-alpha.30`,
which no release ships yet:
the record of locks read or written is asked before the mount table's answer for a folder above the lock's own folder,
because a file system mounted above it can hide the folder the lock was read in,
and a folder the table names is still the lock's own answer when it is the lock's own folder.
The README states the order as that branch asks it.

The record is `<data home>/monochromatic-dev/mpm-shadow/read-locks`,
one `lock <path>` a line,
written by a run that read that lock or wrote it and by no read-only verb;
a run that could not write it says so in the same report,
because a later run would otherwise read that lock as not there.
Those sentences said the record held the locks a run read and no other,
which is what it held until the merge `1cc3d688d4` of 2026-11-30,
when `install --global` and the other writing runs began to record the lock they leave;
since the commit `c1222f33dd` of 2026-12-01T05:33:29-05:00 every sentence about the record here,
and every sentence about it in this package's `README.md`,
names both,
and the words that stood are the ones this paragraph has just named.
`cargo-shadow` keeps the same kind of record for its mount points,
and this rule is that rule with this tool's record in place of a register of mounts.

The states a person meets:
a link whose target is gone,
a folder this run cannot list,
a file where a folder belongs,
a lock whose own folder is gone and whose record names it,
a lock whose record cannot be read,
an empty folder where the tool's own tree begins,
and the same empty folder on a machine that never ran `--global`,
which is the state before anyone ran it and still names nothing.
A mount point whose file system is away and whose folder something wrote into while it was away,
on an account that never read the lock there,
is the state this rule cannot close:
its folder holds entries,
the mount table does not name it,
and no record names a lock below it.
That answer is a register of mounts.
This machine's ZFS datasets are not in one.
This section said the README named that state and that answer,
and the README did not:
it called everything the facts in this section's F1 do not catch the state before anyone ran `--global`,
which the read of `0.2.7-alpha.30` named M-4.
The round that answered L-6 and M-4 mended the README,
which now names the open state,
what a person in it loses,
and the register of mounts as the answer that would close it.

Red,
on the released binary and in this round's fixtures:
the machine-wide lock named `foo`,
`bar` and `cargo/ripgrep` 14.0.0,
the checkout's lock dropped all three,
and `~/.config/monochromatic-dev` was a link whose target is not there.
`list` ended 1 with `would remove` the pnpm package and the uv tool,
the real `prune --managers` removed both,
and the real `prune --toolchain` deleted the version folder.
Green,
with this branch's build and the same fixture:
`list` and `prune --managers --dry-run` end 0 with one line per kept install,
the real `prune --managers` removes nothing,
the real `prune --toolchain` refuses with exit 1,
and all three installs stand.
The other states of the matrix agree:
an empty folder where the lock's folder was keeps in this build and removed everything in the release,
a lock whose folder is gone keeps when the record names it and removes when the record names only the checkout's own lock
(which is the note-older-than-the-lock state),
a record this run cannot read keeps,
and a machine that never ran `--global` removes in both.

### F2: a comparison the tool cannot make removes nothing, and the note comes first

Held,
and fixed.
What the read found:
with `rustup show` unreadable the plan compared rustup rows by their channel text,
which removed a toolchain a second lock spells `stable-gnu`,
and the note about the fallback was printed after the removal line in `install` and after the `would remove` line in
`list`.
Now the plan keeps every rustup entry the question would have decided about,
with a line naming the question,
the channel and the command that removes the toolchain by hand,
and the note about the question is a plan notice printed before any removal line by `install`,
`list` and `prune --managers`.
The answer side never decides the other way either.
A run that could not read the tuple keeps those entries before any manager is asked about them,
so no listing is asked for a toolchain that comparison would have decided.

Red,
the released binary:
the checkout's lock drops its `stable` row while the other worktree's lock names `stable-gnu`,
and `rustup show` exits 1.
`install` printed `removed the rustup toolchain stable …` and then the note,
rustup no longer held `stable-x86_64-unknown-linux-gnu`,
and every later run ended the same way.
Green,
this branch's build and the same fixture:
`install` prints the note first and the kept toolchain second,
no removal line appears,
`rustup toolchain uninstall` is never called,
and rustup still holds the toolchain after every verb.
The same holds for `show` printing no `Default host: ` line and for `show` failing after printing its lines.
The control is the same fixture with `show` answering:
both builds compare by the resolved directory and keep the toolchain for the other lock's own spelling.

What the taken way costs:
a toolchain whose row has left stays on the machine until `rustup show` answers,
which is a leftover install;
what removing on the comparison costs is a toolchain another checkout runs.

### F9: the record said the locked worktree with its files loses its installs; the binary keeps them

Held,
and fixed in the record alone,
because the binary is what the record now says.
The alpha.28 section said,
under L2's "What the taken way costs",
that a locked worktree on a commit with no lock file loses the installs a lock nobody can read might name,
by its own files saying the commit names nothing.
No release does that:
a locked registration takes the branch that keeps what the lock may name whatever its slot holds,
and `0.2.7-alpha.29` does it too.
The round ran that state on the released binary
(`gitthere_nolock_locked` in the twenty worktree states the alpha.28 read built).
`foo` and `bar` and the cargo version stand there,
`prune --toolchain` refuses,
and `git worktree unlock <the worktree>` is the only command that ends the keep.
The alpha.28 section's paragraph now says that,
with the run beside it.

### The seven Lows, each fixed or left with its reason

- F3,
  lines that misdescribe two states:
  **fixed**.
  A locked slot this run cannot list is a fourth state,
  with a line saying the folder is there and cannot be listed and a remedy that checks the account's rights,
  and the prunable worktree line says what git's own mark means instead of calling the directory empty
  (this machine held one prunable entry when this round measured it,
  `git worktree list --porcelain` naming it once and `ls -A` counting 50 entries in its directory,
  and the release called that directory empty).
- F4,
  the words for a link loop,
  a folder and a truncated lock:
  **fixed**,
  one remedy per state,
  and `prune --toolchain` says `nothing was deleted` and names the remedy for a text that is not a lock.
  The dangling-link line now names the link's target,
  which the read asked for and a person needed `readlink` to learn.
  The released binary's refusal for a lock cut short was
  `<the lock> is not JSON: EOF while parsing a string at line 1 column 36` and nothing else.
  This build's is the same sentence and then `nothing was deleted`,
  then the three commands that put a committed copy back and the sentence about a lock a dying write cut short
  (`s50-cut-short-a29.txt` against `s50-cut-short-mine.txt`).
  A folder where the lock belongs earns
  `the path is a folder and not a lock file: move the folder aside and put the lock file there`,
  and the release had no sentence for it at all
  (`s50-folder-a29.txt` against `s50-folder-mine.txt`).
- F5,
  `prune --toolchain` without a checkout lock deleting in silence:
  **fixed**,
  with the words the other three verbs print for the same state.
  The released binary deleted the version folder no readable lock named,
  and this branch's build refuses and leaves it
  (`s50-own-absent-a29.txt` against `s50-own-absent-mine.txt`).
- F6,
  record entries this release cannot decode being erased at the next write:
  **left**,
  and named open in the README.
  Nothing is removed for an entry nobody read,
  so the property this round is about holds there;
  keeping such an entry as it stands needs a record type that carries a text this release cannot read,
  which is a redesign of the record's own shape.
- F7,
  the old-copy cleanup reading a state the lock reader keeps the other way:
  **fixed**.
  A worktree git lists and marks prunable whose directory is missing is a place this run could not search,
  so the old copy stays with a line naming the worktree and the two remedies.
- F8,
  the tests of the last fix passing with the guard removed:
  **fixed**.
  Every guard this round added has a control that fails with the guard removed,
  and the two tests of the alpha.28 fix whose removal assertions passed either way now answer a manager listing that
  would remove,
  so the assertion is about a removal and not only about a line.
- F10,
  another worktree's unreadable record skipped without a line:
  **left**,
  and named open in the README.
  Skipping only keeps what that record names,
  and a line would need a channel from the record reader to the plan that does not exist yet.

### The states of the machine-wide lock, and what each arm did

Each state is one account:
the checkout's lock drops `npm:foo`,
`pipx:bar` and `cargo/ripgrep` 14.0.0,
a version folder of `ripgrep` 14.0.0 stands,
and the machine-wide lock names all three,
so the released binary removes all three in every state where it reads that lock as naming nothing.
`state` is the state of the folder above the machine-wide lock;
`kept` is whether all three installs stand after `list`,
`prune --managers --dry-run`,
the real `prune --managers`,
`install`,
`prune --toolchain --dry-run` and the real `prune --toolchain`.

```text
state               | arm  | kept | list | prune --toolchain | record of locks read or written
control             | a29  | yes  | 0    | 0                 | (none)
control             | mine | yes  | 0    | 0                 | names the lock
dangling link       | a29  | no   | 1    | 0                 | (none)
dangling link       | mine | yes  | 0    | 1                 | (none)
link loop           | a29  | yes  | 0    | 1                 | (none)
link loop           | mine | yes  | 0    | 1                 | (none)
folder not listable | a29  | yes  | 0    | 1                 | (none)
folder not listable | mine | yes  | 0    | 1                 | (none)
folder gone, nothing planted | a29 | no | 1  | 0                 | (none)
folder gone, nothing planted | mine | no | 1 | 0                 | (none)
folder gone, record names it | a29 | no  | 1    | 0                 | names the lock
folder gone, record names it | mine | yes | 0   | 1                 | names the lock
empty folder where it lived  | a29  | no   | 1    | 0                 | (none)
empty folder where it lived  | mine | yes  | 0    | 1                 | (none)
record cannot be read         | a29  | no   | 1    | 0                 | (none)
record cannot be read         | mine | yes  | 0    | 1                 | (none)
record names another lock only | a29 | no   | 1    | 0                 | names the checkout's lock
record names another lock only | mine | no  | 1    | 0                 | names the checkout's lock
```

Two rows are the states the rule leaves as they were:
a machine where nobody ever ran `--global` removes in both arms,
which is the fifth and the sixth row,
and a record that names only another lock is a note older than this lock,
so it names nothing in both arms.
The link loop and the folder this account cannot list kept in the release already and keep here,
which is why they are controls rather than fixes
(`s48-<state>-<arm>.txt` for each row,
and `summary-of-s48-the-machine-wide-lock-states.txt` for the table).

The read-only verbs write nothing,
and the record of locks read or written is what a writing verb writes:
a listing of the whole fixture account of 144 entries is identical before and after `list`,
`prune --managers --dry-run`,
`prune --toolchain --dry-run` and `install --lockfile-only`,
the record absent after them,
written by the real `prune --managers`,
and written again after it was removed and one more real prune ran
(`s43-readonly-verbs-mine.txt`;
the same comparison on the released binary shows the record absent at all three points,
`s43-readonly-verbs-a29.txt`,
and the positive control that removes two installs makes the comparison differ).

### The controls this round added

Each guard,
removed from a copy of the file and put back byte-identical,
with the test that holds it failing while it is gone:

```text
G1 the machine-wide lock's absence is asked about, at the one place the list of known locks is built
G2 a run records that it read the machine-wide lock, which is the only witness a later run has
G3 a link above the lock answers the reader's clause, so the path is not read as a lock that is not there
G4 a rustup entry the host tuple would have decided about is kept when that question could not be read
G5 the notice about a question that could not be read is printed before every removal line
G6 prune --toolchain refuses a scope whose own lock is not there
G7 a locked slot this run cannot list is not read as an empty folder
G8 the old-copy cleanup names a prunable worktree whose directory is missing
G9 a lock whose bytes cannot be read earns the remedy for the state it is in
```

### The sentences this round checked

- README:
  the known-locks passage now says the machine-wide lock's absence is a state with a rule,
  names the record and the four facts,
  and says a read-only verb writes nothing.
- README:
  "`prune --toolchain` … refuses for each of the states whose lock cannot be read" was false for a scope with no lock of
  its own,
  and it is true now.
- README:
  the rustup passage said a run that could not read the tuple compares by channel text alone,
  which is what removed a toolchain;
  it now says nothing is removed on that comparison and prints the two lines.
- README:
  the prunable worktree line and the locked slot's fourth state are quoted as they print.

### The released binary against this round's build, on a healthy fixture

Both arms ran `install`,
`list`,
`prune --managers --dry-run`,
`prune --managers`,
`install`,
`prune --toolchain --dry-run` and `prune --toolchain` in accounts of the same layout whose machine-wide lock is there
and readable.
No line differs and no exit status differs (`s48-control-a29.txt` against `s48-control-mine.txt`),
and no install moves in either.
The comparison is shown able to see a difference:
the same scenario with the folder above that lock replaced by a link to nothing differs in the lines,
in the exit of `list` and in the three installs that stand afterwards.

### What this round did not run

- A real `pnpm` or `uv` or `cargo` or `bin` or `rustup`,
  as the stand-ins and the FakeRunner stood for them,
  and every install and removal in the fixtures went through one.
- A real unmounted file system:
  the mount point states were planted as the folders and records those states leave,
  because nothing in this round mounts anything.
- A register of mounts (`/etc/fstab`),
  and a machine whose config area is a mount point that was never mounted on this account and never recorded:
  that state is the one named open above.
- `update` and `outdated` and `verify-archive`,
  whose routes need the network.
- The daily update itself.
- Windows and macOS:
  a system without `/proc/self/mountinfo` reads no mount table,
  so an absent machine-wide lock inside the tool's own config area is a lock this run could not read there,
  which is the direction that keeps,
  and the record's line and the empty folder's line are the ways out.

## The rounds `0.2.7-alpha.37` carries: a refusal's own line breaks, a relative launch record, and two splits (written 2026-12-06T10:16:15-05:00)

First shipped:
`0.2.7-alpha.37`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.36` is the release before it,
whose release commit is `a9243d65c9`,
read in `doc/second-pass-read-of-0.2.7-alpha.36-of-2026-12-06.md`
(no High,
no Medium,
five Low).

Status:
**unapproved and non-final**.
Each round below was read by a merge owner of the coordinating session,
one Claude Sonnet reader each,
the same vendor as the session,
so no review here is independent.

### A refusal's own line breaks reach the terminal (issue 6882)

Merged as `b10ed11606` at 2026-12-06T09:28:23-05:00,
and issue 6882 closed on the push.
The three refusals the shim builds now print as several lines
(the nesting refusal,
the missing-real-`mpm` refusal and the start failure);
other refusals built with line breaks still print as one line,
as the plan and lock disagreement in `src/toolchain/agree.rs` does
(the read of `0.2.7-alpha.37`,
its L1;
this sentence first said every refusal):
the built program printed the nesting refusal as one line before the change and seven after,
and the missing-real-`mpm` refusal as four.
A printed path keeps the escape of its own line break.
Two new controls were red by name first and green after,
in a suite of 1499 with six skipped.
The crate's format check was red at the round's tip,
because the round ran no formatter,
and `7a27c6b5e7` is the formatter's own layout of the three files,
after which the check reads clean.

### A launch record whose `real` field is relative is read in its own folder (issue 6768)

Merged as `8335bf54fd` at 2026-12-06T09:45:53-05:00,
in the four shadow crates at once,
and issue 6768 closed on the push.
`record_target` hands an absolute `real` on as written
and joins a relative one to the folder the record lies in.
The control was red by name first in each crate,
and `mpm-shadow`'s suite after it passed 1498 of 1498.
`mpm-shadow`'s own walk of a launcher chain,
in `src/toolchain/launcher_chain.rs`,
still resolves a record's `real` against the process's folder;
the toolchain writes every record with an absolute path,
nobody has met a relative one there,
and nothing is lost when one is met,
so it is this sentence and no round.

### The README's Cleanup wording (`0e97837a0b`), the round this section first left out

Committed at 2026-12-06T07:55:40-05:00,
README only
(14 lines added,
4 removed),
and shipped in the archive's `README.md`.
It answers three Lows of the read of `0.2.7-alpha.36`:
L1 (the number order reaches only names `compare_versions` calls Equal),
L4 (one README sentence wider than the code),
and L3 in part (two newest is a limit only where every name is placed);
L3's question of an exception no owner record holds waits in `doc/handover/questions-for-the-owner.md`.
L2 (the line's words and reach) and L5 (five branches with no control,
and one test's example) stay open.
The read of `0.2.7-alpha.37`,
its L3,
found this round missing here.

### The leftovers of a killed install, and the plan of a retirement, each come under the line limit

Merged as `2d862482e0` at 2026-12-06T10:06:53-05:00
and `0159c34528` at 2026-12-06T10:14:37-05:00.
Both move code into a private sibling and change nothing it does:
the merge owner read each diff as a move,
the suite held the same 1497 names before and after each,
and the line-limit finding on each file is gone.

## The rounds `0.2.7-alpha.38` carries: refusals print their line breaks, every prune case names its process table, and the sweep opens only a folder (written 2026-12-06T14:06:29-05:00)

First shipped:
`0.2.7-alpha.38`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.37` is the release before it,
whose release commit is `556f2c5b40`,
read in `doc/second-pass-read-of-0.2.7-alpha.37-of-2026-12-06.md`.

Status:
**unapproved and non-final**.
Each round below was read by a merge owner of the coordinating session,
one Claude Sonnet reader each,
the same vendor as the session,
so no review here is independent.

### Every refusal built with line breaks prints them

Merged as `ebea03f4d4` at 2026-12-06T12:29:25-05:00
(74 files of this crate).
The four refusals still printed as one line
(the plan and lock disagreement,
the frozen policy,
the lock preparation and the `cargo binstall` refusal that finds no archive)
now leave through the shim's writer as several lines;
the nesting note stands beside its stage again;
the README's sentence about the nesting refusal says what the program prints.
It answers L1,
L2,
L4 and L5 of the read of `0.2.7-alpha.37`.
The whole suite passed 1507 of 1507.
Named and not held:
`tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs` still asserts the nesting refusal with a substring,
and the `cargo binstall` refusal was not run at the built program.

### The published-archive case names the process table its verdict rests on

Merged as `26e0dabb04` at 2026-12-06T12:12:00-05:00
(five files).
The case of `published_archive_tests` that stopped a whole run and passed alone arms `read_the_table_as` with `a_scan_that_holds_nothing`,
so its verdict no longer turns on which processes this account runs,
and a stand-in of its own proves the keep.
The whole suite passed 1500 of 1500.

### Every case that prunes names the process-table answer it judges by

Merged as `2e3529dedf` at 2026-12-06T13:48:54-05:00
(eleven files).
Every case of the crate's tests that drives `prune_toolchain` arms the seam first,
except the three whose claim is the real read of this account's table,
which the README names with their reason.
The whole suite passed 1507 of 1507.
Named and not held:
the cases under `tests/` that run `prune --toolchain` through the built program still read the live table,
because the seam is a thread-local and cannot arm a child process.

### The sweep of abandoned start folders leaves a link alone

Merged as `686c3e7891` at 2026-12-06T11:53:30-05:00,
in the file the four shadow crates share,
`src/shadow_identity/start_name_directory.rs`;
the README's sentence about what the sweep removes was made true by `b0d01043bc`.

### The sweep opens no entry that is not a folder

Merged as `87d9c27e05` at 2026-12-06T14:03:29-05:00,
in the same shared file:
the sweep reads each entry's own record first and opens only a folder,
so a named pipe called like a start folder no longer makes every compiled start wait
(the read of `pnpm-shadow` `0.1.3-alpha.5`,
its M1,
a regression of `f0d3e5460a` in all four shadow crates).
The whole suite passed 1508 of 1508.
Named and not held,
each a state nobody has met:
a folder replaced by a pipe,
or by a link to the folder already read,
between the record read and the open.

### The shared program check, and one line of another session's

`ddae803b9b`,
the `pnpm-shadow` round on refused starts of 2026-12-06T11:57:16-05:00,
changed this crate's copy of `src/shadow_identity/vetted_program.rs`,
which the four shadow crates keep as one blob.
`f7cb5ba3d3`,
another session's documentation round of 2026-12-06T13:56:36-05:00,
changed one line of this crate.

### What the read of `0.2.7-alpha.38` corrected in this section (a note of 2026-12-06T15:26:33-05:00)

The release read (`doc/second-pass-read-of-0.2.7-alpha.38-of-2026-12-06.md`) ran the built program,
and found three things this section says wrongly or leaves out.
First,
the `cargo binstall` refusal is not among the refusals `ebea03f4d4` changed at the program:
it reaches a person through the install report on standard output,
never through the shim's refusal writer,
and alpha.37 already printed it as several lines
(that read's L1).
Second,
two commits that change comments only in shipped and test files reached this release after this section was written,
through the merge `5946962bc1`:
`58f6037591` (doc comments broken at clause boundaries in 30 files)
and `0dba8d02e6` (four doc comments and one moved `use` line in 4 files),
as that read's L3 says.
Third,
L6 of the read of `0.2.7-alpha.37`,
the last assertion of the relative-record control,
is still open
(that read's L5).

## The rounds `0.2.7-alpha.39` carries: each store has its own cleanup unit pair, and the README says what the pass keeps (written 2026-12-07T06:30:23-05:00)

First shipped:
`0.2.7-alpha.39`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.38` is the release before it,
whose release commit is `78b7acd896`
(its tag points at the merge `fa2784e302`,
whose second parent that commit is),
read in `doc/second-pass-read-of-0.2.7-alpha.38-of-2026-12-06.md`.

Status:
**unapproved and non-final**.
The round below was read by a merge owner of the coordinating session,
one Claude Sonnet reader,
the same vendor as the session,
so no review here is independent.

### Each store gets its own cleanup unit pair

Merged as `752738da4a` at 2026-12-07T06:28:01-05:00
(ten files,
450 lines added and 71 removed outside the test file).
The owner chose "One pair per store (Recommended)" on 2026-12-07
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "`mpm-shadow`'s cleanup unit is one pair per store").
The units are named `mpm-shadow-prune-repo` and `mpm-shadow-prune-global`,
a service and a path unit each,
with the store word taken from `ScopeKind::store_word` in `src/toolchain/scope.rs`;
an install retires an earlier release's pair whose name carries no store.
The README's number order sentence now says the pass never deletes the newer of two names it cannot tell apart,
and names `v2.0.0` against `v1.9.0` and `r-b1001` against `r-b999` as still ordered wrongly;
its hidden-process rule is the session's reading of the owner's answer "Age rule,
gap accepted (Recommended)",
quoted,
and no longer attributed to the owner's answer of 2026-11-29.
The control `each_store_gets_a_pair_and_a_second_install_replaces_only_its_own` failed by name before the change,
and the whole suite passed 1511 of 1511,
with 8 skipped.
Named and not held:
only the pair control has a red log,
and the retirement and refusal controls have none;
the help text of `service-install` types both service names,
while every written name is derived;
the retirement removes the earlier pair whichever store installs first,
so the other store's pass starts only at its own install;
`repo` and `global` are the round's pick,
and the owner's veto stays open.

### What `0.2.7-alpha.39` did on this machine when its units went in (2026-12-07)

Released by crate-release run 47811153759,
its lock row moved alone in `774b8b39d4`,
and installed here at 2026-12-07T06:37:49-05:00;
`mpm-shadow --version` printed `mpm-shadow 0.2.7-alpha.39`.
The coordinating session then installed one unit pair per store,
as it determined that morning,
veto open,
taking one dry listing of each store first.

The checkout's store's dry listing named its install marker and one download,
`downloads/android-sdk-24.0-commandlinetools-linux-17093898_latest.zip`.
`mpm-shadow service-install` wrote and enabled `mpm-shadow-prune-repo.path` and `mpm-shadow-prune-repo.service`,
and the pass the path unit started deleted exactly those two
(the service's journal,
`Result=success`).

The machine-wide store's dry listing named its marker,
`cargo/md-viewer/0.3.19`,
and the llama.cpp builds `b1392` and `b1398`.
`mpm-shadow service-install --global` first refused with exit 1:
the store's exposure farm held no `mpm-shadow` link,
so the unit would have run nothing,
and the refusal named `mpm-shadow install` as the way on.
`mpm-shadow install --global --frozen-lockfile` then installed nothing
(0 installed,
60 unchanged) and gave the farm its link to the installed `0.2.7-alpha.39`,
as "The farm also carries the running `mpm-shadow`" in the README says a sync does.
The second `service-install --global` wrote and enabled `mpm-shadow-prune-global.path` and `mpm-shadow-prune-global.service`,
and its pass deleted exactly the four entries its listing named
(`Result=success`).
No earlier pair with no store in its name stood on this machine to retire.

## The rounds `0.2.7-alpha.40` carries: the machine-wide refusal names `install -g`, and the retirement keeps an edited unit file (written 2026-12-07T08:51:19-05:00)

First shipped:
`0.2.7-alpha.40`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.39` is the release before it,
whose release commit is `5c3a8a93fd`,
read in `doc/second-pass-read-of-0.2.7-alpha.39-of-2026-12-07.md`.

Status:
**unapproved and non-final**.
The round below was read by a merge owner of the coordinating session,
one Claude Sonnet reader,
the same vendor as the session,
so no review here is independent.

### The refusal names the scope's own install, and the retirement keeps what it did not write

Merged as `6bd59310c5` at 2026-12-07T08:48:51-05:00
(eleven files,
1460 lines added and 177 removed outside the test files).
It answers M1,
L1,
L2,
L3,
L4,
L5 and L8 of the read of `0.2.7-alpha.39`.
`service-install --global` refusing for a missing farm link now names `mpm-shadow install -g`,
and a checkout's refusal names `mpm-shadow install`.
The retirement of an earlier release's unit pair keeps,
and names,
any file that is not that release's own text,
and its report line names the store the retired path unit watched and the other store's command;
the source comment no longer says the owner decided the retirement.
The README says the install ends before it enables anything when a removal fails,
that the hidden-process comparison may place a start one second early,
and that the number order rule deletes a name two kept names outrank even when it cannot tell that name from a third;
three older pages carry `0b1280d8f6` and its time.
The whole suite passed 1516,
with 8 skipped,
and the seven new controls pass by name;
the refusal's control and five of the six retirement controls failed by name before the change.
Named and not held:
the sixth retirement control has no red;
a kept earlier pair stays enabled beside the new pair on one marker,
so one marker may start two passes,
a state nobody has met.

### Commits on `main` that this section names

`6a372fdb37` (three stray `///` markers removed from `src/shadow_identity/start_name_directory.rs`)
and `1944639193` (three README lines on the one window in which the sweep still waits at a pipe)
shipped in `0.2.7-alpha.39` with no section,
as that release's read found (its L7).
`5147d94a3f`,
`00ff17de6c` and `1c8f86686a` changed only this folder's pages after `0.2.7-alpha.39`.

## The rounds `0.2.7-alpha.41` carries: a musl platform takes only a musl asset, and every refused start prints its exit status (written 2026-12-07T18:37:01-05:00)

First shipped:
`0.2.7-alpha.41`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.40` is the release before it,
whose release commit is `2d55dbebbc`;
no read of it exists yet,
and the read of `0.2.7-alpha.41` covers both.

Status:
**unapproved and non-final**.
Each round below was read by a merge owner of the coordinating session,
one Claude Sonnet reader,
the same vendor as the session,
so no review here is independent.

### A musl platform takes only an asset whose name says musl

Merged as `da621b4ae2` at 2026-12-07T16:58:30-05:00
(four files under this package,
138 lines added and 21 removed).
A release that names no musl asset leaves both musl keys out,
and an install on such a platform refuses in the sentence it already printed.
The two controls were committed red first and are red by name on the code before the change.
The committed lock keeps its rows until a release carrying this change runs `mise run toolchain:update`.

### The launcher's refused start prints the exit status, and names the program it could not start

Merged as `825516d1a6` at 2026-12-07T17:46:03-05:00
and `f130b090ad` at 2026-12-07T18:35:33-05:00
(four files each under this package).
One function holds the exit-status sentence;
the shadow mode prints it as before,
and the launcher's two arms that end 126 print it after the remedy or the cause.
The second merge makes the launcher's sentence name the program it tried to start,
where the first said `mpm`'s own for every start;
the shadow mode's sentence is byte for byte what it was.
No control pins the shadow mode's own clause;
its sameness rests on the merge owner's comparison and the round's kept invocation.

### The start control reads only a file the crate ships

Merged as `769d8a5cd4` at 2026-12-07T16:33:04-05:00
(one file under this package).

### The package's task file declares `buildAndLint:types`

Merged as `05b6ef1c29` at 2026-12-07T17:14:31-05:00
(three lines of this package's `mise.toml`),
on the owner's answer that a task does only what its name says.

## The rounds `0.2.7-alpha.42` carries: a platform the lock has no row for is told its state and the steps that settle it, and the crate package ships the file its code reads (written 2026-12-07T21:45:44-05:00)

First shipped:
`0.2.7-alpha.42`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.41` is the release before it,
whose release commit is `b8110af321`;
its read is `doc/second-pass-read-of-0.2.7-alpha.40-and-alpha.41-of-2026-12-07.md`,
with no High,
two Medium and eight Low findings.
The two rounds of this release answer the two Medium findings.
It carries no round on the eight Low findings.

Status:
**unapproved and non-final**.
Each round here was read by a merge owner of the coordinating session,
one Claude Sonnet reader,
the same vendor as the session,
so no review here is independent.

### A platform the lock has no row for is told the state and the steps that settle it

Merged as `2b0bded0a5` at 2026-12-07T21:41:54-05:00
(seven files under this package,
913 lines added and 18 removed),
after two runs of its round.
It answers M1 of the read.
The sentence printed before named two steps and neither could settle the state:
no other machine resolves a row a release does not name,
and the plan has no field that adds a platform.
The refusal now names the tool,
the platform,
the four platform ids a lock records and the rule that left the row out.
A platform the lock records is told two steps:
a version whose release carries a build it can take,
then the named `update` and an install;
or an install that reads no artifact row.
A platform the lock never records is told the second step only,
because no plan and no release gives it a row.
The record is `doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`.

The second run corrected the README's bullet "Lock rows",
which had said two steps for every platform,
and added a control that pins the line for a recorded platform whose name does not end in `-musl`.
That control was red by name from a planted word and green once the word was taken back.

What the round and its reader say is not shown:
no built program printed the `-musl` line,
the install that reads no artifact row was read from source and not run,
and the control that stages a stand-in release has no red of its own.

### The crate package ships the file its code reads

Merged as `9533394658` at 2026-12-07T19:02:39-05:00
(two files under this package,
724 lines added,
six of them outside the test).
It answers M2 of the read.
`Cargo.toml` lists `src/toolchain/manager_installs/rustup_target_tuple_parts.txt` in `include`,
so `cargo package` of this crate verifies again.
The control `tests/the_package_carries_every_file_the_packaged_code_reads.rs` asks `cargo package --list`
which files the package holds,
and fails when a source the package compiles reads a file the listing lacks.
It was red by name before the `include` line.

### One line of the identity rule's copy

`0a2e13b57d` changed one doc line of `src/shadow_identity/vetted_program.rs`,
so the four copies of the identity rule in the four shadow tools stay byte for byte equal.
It reached `main` in the merge `89d994bc0f` of a `search-shadow` round.

### What this release's lock step does to this tool's own rows

Stated,
with no round opened.
This tool's releases carry a build for `x86_64-unknown-linux-gnu` and one for `aarch64-unknown-linux-gnu`
and nothing whose name says `musl`
(the assets of `0.2.7-alpha.41`,
read with `gh release view` on 2026-12-07).
Under the rule `0.2.7-alpha.41` shipped,
the lock step after this release leaves `linux-arm64-musl` and `linux-x64-musl` out of this tool's row,
as it did for `cargo:monochromatic-cargo-shadow` and `cargo:monochromatic-search-shadow`.
A person on a `musl` machine meets another refusal first:
`mise run toolchain:install` reads the lock's `mpm-shadow` row for the platform,
and with none it stops in `package/monorepo-task/core-exec/src/mpm-shadow-lock-logic.ts`,
in a sentence that names version `0.2.7-alpha.42`,
which the release workflow says goes to GitHub releases only,
so no registry install gives it and no release archive of this tool runs on `musl`.
The sentence this release mended is printed only by a copy of the tool already built for `musl`.
No container file or workflow of the repository installs the toolchain on a `musl` platform,
so no recorded run meets the refusal.
Corrected at 2026-12-07T22:01:40-05:00:
the search this sentence first cited skipped the hidden folder `.github`,
so it had read no workflow and proved nothing about them.
Searched again with hidden folders read,
and with a search that must find something as its control
(`toolchain:install` under `.github`:
one workflow,
`music-player-release.yml`):
that workflow names `toolchain:install` in its Android job only;
its Alpine jobs build with Alpine's own Rust inside `package/music-player/desktop-app/Containerfile.alpine`,
which installs nothing from the lock,
and the workflow reads `toolchain.lock.json` for the Rust version and for the `linux-x64` row of one tool.
The two `musl` keys this release's lock step took out pointed at the `gnu` archives
(read from the lock at `8f1d8dfd68`),
so a `musl` machine was handed a build made for glibc before,
and is refused now.
The way to give those platforms a row is a `musl` target in the release workflow's build of this tool.

## The rounds `0.2.7-alpha.43` carries: every step the refusal prints is carried out by a control, and the documents say what the code does about `musl` (written 2026-12-08T02:54:25-05:00)

First shipped:
`0.2.7-alpha.43`,
the release this section was written before,
as the README's section "What a release note must hold" asks.
`0.2.7-alpha.42` is the release before it,
whose release commit is `8f1d8dfd68`;
its read is `doc/second-pass-read-of-0.2.7-alpha.42-of-2026-12-07.md`,
with no High,
five Medium and nine Low findings.
The two rounds of this release answer four of the Medium findings and two of the Low.
The fifth Medium was a sentence of the record,
corrected by hand in `88da1eb2e2`.
The release carries no round on the other seven Low findings.

Status:
**unapproved and non-final**.
Each round here was read by a merge owner of the coordinating session,
one Claude Sonnet reader,
the same vendor as the session,
so no review here is independent.

### Every step the refusal prints is carried out by a control

Merged as `9fcaf690cb` at 2026-12-08T01:27:23-05:00
(fifteen files under this package,
3081 lines added and 99 removed),
after two runs of its round.
It answers M-1,
M-2 and M-3 of the read.
Who is refused is unchanged:
the loop of `artifact_for_host` that looks the platform's row up is the one `0.2.7-alpha.42` ships.
What changed is the text a refused platform is told.
A step is printed only where a control carries it out,
and a step no control can carry out is not printed.

- On a platform the lock records,
  the `cargo:`,
  `npm:` and `pipx:` forms are printed and a control carries each out;
  `go:` is printed only where the plan declares a `go` row.
- On a platform no lock records,
  only the `cargo:` form is printed.
  The other three are named as no step there,
  each with the row it needs,
  and a new step is printed and carried out:
  the entry's `os` set to a family list the platform is not in.
- The line about a build from a checkout says the build gives the machine the program
  and does not end the refusal by itself.
- A tag is carried in both of its spellings.

The whole suite of the crate ran on the round's last commit with 1551 passed and 8 skipped.

What the round and its reader say is not shown,
each stated with no round opened:
on a recorded `musl` platform the `go:` form is printed where the plan declares a `go` row with a `musl` artifact,
and the control that carries it out runs on `linux-arm64`,
the same code path;
and `kind_of_a_dropped_name` still stops the program for a table entry with no kind,
which no person can meet,
because both tables are the crate's own constants and a control walks them.

### The documents say what the code does about `musl`, and the READMEs state the glibc the Linux archive needs

Merged as `9d9c8710a6` at 2026-12-08T02:47:26-05:00
(seven files under this package,
698 lines added and 41 removed,
and one section in the README of each of the three sibling tools),
after one run of its round.
It answers M-4,
L-6 and L-8 of the read.

- The README and `doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md` no longer say that the next lock step
  leaves every `musl` key out.
  An exact request the lock already holds keeps every row it holds,
  so a pinned request keeps its `musl` keys while its text is unchanged,
  and a floating request's keys go on the next `update` that resolves it.
  On the lock of `main` the page's own count answers two keys of one tool.
- The README,
  three comments of `src/toolchain/update_github_assets.rs` and a test's doc say what the rule rests on:
  the loader a dynamically linked glibc build asks for,
  which a `musl` machine lacks.
  No asset name says which C library a program was built against.
- The record page states the refusal's text on each of its three arms as the code prints it since `9fcaf690cb`.
- This page's section on `0.2.7-alpha.42` says a person on a `musl` machine meets the refusal of
  `mise run toolchain:install` first.
- The README's new section "The C library the Linux archive needs" says the Linux archive is linked against
  glibc 2.39 and starts on a host with glibc 2.39 or newer,
  and that no archive runs on a `musl` machine.
  The reader checked that against the newest published Linux archives of the four shadow tools,
  eight in all:
  each asks for `GLIBC_2.39` as its highest symbol version,
  and no release publishes a `musl` archive.

Two new controls hold these documents:
`tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs`
and `tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`.
Each was red by name before the documents changed.
`08ee6dfd7d` gave both files the formatter's layout,
and `88ae7c73fe` mended one clause of the record page by hand:
for a Linux host whose CPU the lock never records the printed `os` example names `macos`,
and the page now says the entry stays only for the hosts whose family that list names.

On `main` at `08ee6dfd7d` the reader ran the crate's format check,
clippy for every target and the whole test task,
each once.
All three ended 0,
with 1553 tests passed and 8 skipped.

What the round and its reader say is not shown:
the two controls hold the documents to fixed sentences and read neither the lock nor `src/toolchain`,
so they do not hold the documents to what the tool does;
the counts of refusals the page gives for a host the lock never records are counts of the lock's rows,
and no install was run on such a host;
and the printed sentence itself still says an `os` step keeps the entry for the machines it is for,
which the next read of this crate weighs.

### The dependency lock moved

`635bdf0b00`,
the daily update of 2026-12-08,
changed `Cargo.toml` and `Cargo.lock`.
It is another session's commit and carries no round of this package.

### What the read of this release corrected in this section

Added at 2026-12-08T03:41:27-05:00,
after the release.
The read of `0.2.7-alpha.43` (`doc/second-pass-read-of-0.2.7-alpha.43-of-2026-12-08.md`,
no High,
three Medium and ten Low findings,
its point 7) checked each sentence of this section against the tree at the release tag.
The sentences stand as they were written,
and these five are not true as worded:

- "The release carries no round on the other seven Low findings."
  The first round also mended L-1 and L-3 of the read before,
  L-2 in part,
  and the README's half of L-9.
- "It answers M-4,
  L-6 and L-8 of the read."
  L-6 and L-8 are each answered in part:
  three documents of L-6 still state what the crate does not do,
  and the sentence of the bootstrap that L-8 names is unchanged.
- "On a platform the lock records,
  the `cargo:`,
  `npm:` and `pipx:` forms are printed and a control carries each out".
  `npm:` and `pipx:` are printed only where the plan's manager row can install on the platform,
  and no control carries the `cargo:` form out for a crate of this repository.
- "On a platform no lock records,
  only the `cargo:` form is printed."
  That holds for a plan whose manager rows read artifact rows,
  as this repository's do.
- "A step is printed only where a control carries it out,
  and a step no control can carry out is not printed."
  That is not true of the build from a checkout,
  of the `cargo:` form for a crate of this repository on a `musl` platform,
  nor of the `os` step on a Linux host whose CPU the lock never records.

The read's three Medium findings are M-1,
the `os` step on such a Linux host,
whose printed example names `macos` and so leaves the entry out of every Linux machine that reads the plan;
M-2,
two sentences of the README and the record page that hold for `github:` requests only;
and M-3,
the `cargo:` form printed for a crate of this repository on a recorded `musl` platform,
which cannot work there.
Each is routed by the coordinating session after this note;
none is mended by it.
