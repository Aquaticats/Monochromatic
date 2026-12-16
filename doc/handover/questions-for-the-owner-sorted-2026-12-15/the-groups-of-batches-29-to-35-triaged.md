# The parked questions of batches 29 to 35 triaged

This file triages the 26 groups under `### Batch 29` to `### Batch 35` of
`doc/handover/questions-for-the-owner-sorted-2026-12-15/the-live-entries-grouped-into-batches.md`.
For each group it reads every entry the group cites at its source lines under
`doc/handover/questions-for-the-owner-sorted-2026-12-15/`,
checks the subject against the tree at `origin/main` (`ab3492243a`),
the decision and planning records,
the package docs and `gh issue view`,
and puts each part of the group in one class.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Source line ranges named below are the ranges in the sorted files;
where a line range names the original questions file,
it is the range the group's entry citation gives.

## Counts

There are 26 groups,
split into 34 parts.
A group with parts in one class is counted once,
and a group whose parts fall in different classes is split and each part is counted.

- `ask`:
  3 parts,
  holding 4 questions ready for the owner's question tool.
- `settled by a rule`:
  4 parts.
- `settled by a record`:
  5 parts.
- `a pick with the veto open`:
  20 parts.
- `overtaken`:
  2 parts.

20 groups hold one part.
Six groups are split:
Group 111 and Group 112 hold two parts in two classes,
Group 114 two parts in two classes,
Group 118 two parts in two classes,
Group 126 four parts in four classes,
and Group 127 two parts in two classes.
Group 135 holds one ask part with two questions.

## Groups

### Group 111

Class:
`settled by a rule`,
`settled by a record`

Source lines:
`lines-8297-to-10840.md` lines 439 to 477 (original lines 8976 to 8982).

#### First point: check before the first prompt that the guard is armed

Class:
`settled by a rule`

Rule `SZ2` settles it:
a state nobody has met that could lose work gets the cheapest change that makes it safe (keep or refuse)
and one control,
with no page of alternatives and no measurement.
The state is a Pi that answers its command list without the main-checkout guard extension,
which no run has met,
and it could lose work because a run without the guard could write the main checkout,
as the two rounds of issues 6632 and 6625 did before the guard existed (issue 6636's body);
so the driver adds a readiness check before the first prompt with one control,
rather than putting the two ways to the owner.
The entry and the lack of a guard check stand in `lines-8297-to-10840.md` lines 439 to 477 and
`package/pi-shared/subagent-driver/README.md` lines 820 to 836 and 5960 to 5963.

Source lines:
`lines-8297-to-10840.md` lines 439 to 477;
`package/pi-shared/subagent-driver/README.md` lines 820 to 836,
5960 to 5963 and 5990 to 6004;
issue 6636's body (`gh issue view 6636`).

#### Second point: a worktree outside `.claude/worktrees`

Class:
`settled by a rule`

Rule `WTU` settles it:
every worktree of this repository,
Git's own or a Btrfs or ZFS clone,
lives under `.claude/worktrees/` in the main checkout,
so no worktree of this repository stands outside that folder for the guard to allow;
the guard allows the run's own worktree and paths under that folder
(`package/pi-shared/subagent-driver/src/main-checkout-guard-of-a-run.ts` lines 29 to 35 and 181 to 196).

Source lines:
`lines-8297-to-10840.md` lines 439 to 477;
`AGENTS.md` rule `WTU`.

#### Third point: a shell-command guard on the shell analyzer

Class:
`settled by a record`

The merged change answers it:
issue 6378's branch built the shell-command guard on `@monochromatic-dev/agent-harness-shared-shell-command-analyzer`,
refusing a `bash` call that writes the main checkout
(`package/pi-shared/subagent-driver/src/paths-a-shell-command-writes.ts`),
merged as `05ff2328b4`,
and `package/pi-shared/subagent-driver/README.md` lines 888 to 966 documents what it refuses,
what it allows and what it still leaves unjudged (including a `cd` whose folder the shell computes,
lines 946 to 960).

Source lines:
`lines-8297-to-10840.md` lines 439 to 477;
`package/pi-shared/subagent-driver/README.md` lines 888 to 966;
merge `05ff2328b4`.

### Group 112

Class:
`settled by a rule`,
`overtaken`

Source lines:
`lines-8297-to-10840.md` lines 478 to 495 (original lines 9026 to 9032).

#### The duplicate program name in a fact failure

Class:
`settled by a rule`

Rule `WDQ` settles it:
a defect in something this project controls is fixed,
not put to the owner,
so the fact failure the entry records printing the program's name twice is fixed.

Source lines:
`lines-8297-to-10840.md` lines 478 to 495.

#### The over-budget file

Class:
`overtaken`

The file the entry names stands at
`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_forward_action_planning.rs`
and is no longer over the line budget:
`monochromatic-lint` counts 297 code lines for it,
blank and comment lines excluded,
under the 300 `rust/max-lines` allows
(`monochromatic-lint.config.jsonc` lines 21 to 24),
and reports no `rust/max-lines` finding on it;
its test module stands in the sibling `entry_forward_action_planning_tests.rs`
(entry file lines 405 to 407).

Source lines:
`lines-8297-to-10840.md` lines 478 to 495;
`monochromatic-lint.config.jsonc` lines 21 to 24.

### Group 113

Class:
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 496 to 525 (original lines 9049 to 9056).

What was picked is the alpha.23 read's four picks:
a gap's names are bounded from the package folder's longest name,
U+2800 is left as written with the reason in the README,
a `uses` line in the file rule's list is read and reported as tolerating nothing,
and the remedy for a spaced folder is chosen by whether the folder holds a `.rs` file;
they stand in `package/linter/monochromatic-lint/README.md` lines 2541 to 2658,
2778,
1649 to 1658 and 2613,
and undoing each takes changing the README sentence,
the code branch and its control back to the way not taken the entry names.

### Group 114

Class:
`settled by a rule`,
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 526 to 545 (original lines 9067 to 9072),
563 to 583 (original lines 9139 to 9145) and 647 to 672 (original lines 9315 to 9332).

#### Built picks

Class:
`a pick with the veto open`

What was picked is the four built picks of the two alpha.17 `cargo-shadow` rounds:
a call alpha.16 carried is carried again,
a path the confirming ask reports after a failed start is the route,
a stop job queued on `app.slice` does not fail the call and its wait has a bound that cites the round's measurement,
and the ordinary call keeps one `systemctl` program;
they stand in `package/cargo-shadow/cli/README.md` lines 4759 to 4784 and 4810 to 4895 and in
`package/cargo-shadow/cli/doc/the-route-question-that-is-asked-again-when-one-ask-fails.md` lines 215 to 265,
and undoing a pick takes changing its README and package-document sentence,
the code path and its control.

#### The reexec choice

Class:
`settled by a rule`

Rule `SZ1` settles it:
a state a real run met gets a fix with a control.
The second read of `0.1.5-alpha.17` on 2026-11-27 met a manager reexec after the discovery had answered
in 11 of 24 calls,
each exiting 1,
and the code that makes the scopes is the same in both releases
(`package/cargo-shadow/cli/README.md` lines 4759 to 4784;
entry lines 9315 to 9332),
so the scope's creation that meets a reexec gets a bounded retry with a control,
not a question.

Source lines:
`lines-8297-to-10840.md` lines 526 to 545,
563 to 583 and 647 to 672;
`package/cargo-shadow/cli/README.md` lines 4759 to 4784.

### Group 115

Class:
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 995 to 1017 (original lines 9525 to 9528),
1018 to 1039 (original lines 9529 to 9533) and 1081 to 1111 (original lines 9836 to 9877).

What was picked is the alpha.25 report's three corrections:
a file-name sentence's count covers the characters the edit changes and no others,
a group of dead key lines whose edits give one line is not told it reads and names the lines sharing its edit,
and the folder-less refusal names the placed character's edit,
the count,
and the rename for a character in a real folder's name;
they stand in `package/linter/monochromatic-lint/README.md` lines 2520,
2758 to 2760 and 2613 (merge `9b775dd36c`),
and undoing a correction takes changing the README sentence,
the code and the control back,
with the third item's way not taken written nowhere because the report's own account stops mid-sentence.

### Group 116

Class:
`settled by a record`

Source lines:
`lines-8297-to-10840.md` lines 1040 to 1053 (original lines 9534 to 9536).

The record answers both questions:
`package/linter/monochromatic-lint/README.md` lines 2964 to 2977
states that only a join is bounded by the line limit and what a break may write,
with the three shapes
as its examples,
and `package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md` lines 681 to 742
reports that writing such a tail as a lazy line keeps the rendered text the same (`pandoc --from gfm
--to html` renders each marked output and its lazy variant to byte-identical HTML),
at the cost of raw structure (a blank line planted before the tail stays inside the quotation and list item in the
marked form and moves the tail to a top-level paragraph in the lazy one);
the read leaves it a suggestion to weigh and makes no change.

### Group 117

Class:
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 1054 to 1080 (original lines 9537 to 9545).

What was picked is a `core/processing-failure` at the package's `Cargo.toml` with status `2` for a
package the closure rule could not check for a reason that is not a missing prerequisite;
it stands merged (merge `b7520ed980`,
issue 6667 closed on 2026-11-28 at 21:21:27Z) and stated in
`package/linter/monochromatic-lint/README.md` lines 496 to 506 and 529,
and undoing it takes changing the check's finding and status to another shape.

### Group 118

Class:
`settled by a record`,
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 1112 to 1160 (original lines 9878 to 9980).

#### The skip for an uninstalled toolchain

Class:
`settled by a record`

The amendment of 2026-11-07 in `doc/decision/rust-closure-lint-dylint.md` lines 224 to 249 settles it:
a missing prerequisite is a warning-level skip of `rust/avoidable-closure` with the command that fills it,
not an error and not a silent message,
and the failure shape is kept for failures that are not a missing prerequisite;
`package/linter/monochromatic-lint/README.md` lines 672 to 700 states the same for a library toolchain
this machine has not installed.

#### The other five picks

Class:
`a pick with the veto open`

What was picked is the closure rule round's other five choices:
a guard that treats any `cargo dylint` exiting `0` without printing one compile record as a failure,
causes 1 and 4 staying not a prerequisite,
`active_toolchain` quoting rustup's first standard-error line,
the evidence folder committed under
`package/linter/monochromatic-lint/doc/closure-check-a-run-that-checked-nothing-2026-11-28/`,
and `check_package` taking a sixth positional argument rather than a struct;
they stand merged (merge `b7520ed980`) and documented in `package/linter/monochromatic-lint/README.md`
lines 496 to 560,
672 to 700 and 841,
and undoing a choice takes changing its README passage,
code and control.
The entry's container git-sandbox question is handed to the coordinating session,
not put to the owner.

### Group 119

Class:
`a pick with the veto open`

Source lines:
`lines-8297-to-10840.md` lines 1233 to 1279 (original lines 10379 to 10451).

What was picked is the wrapper's alpha.53 path choices:
follow Git's own path resolution including symbolic links,
answer in the path arm only when Git's own list holds the resolved path,
keep `path_git_picks_for_operand`'s meaning,
route a trailing separator rather than hand it to Git's refusal,
put the findings in `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
and fix the 34 `markdown/semantic-line-breaks` findings with the linter's `--fix`;
they stand merged (merge `d8975442fe`) with
`package/git-policy/cli/src/extra_working_folders_for_one_project/planning_a_worktree_add_and_what_git_made/path_git_resolves_an_operand_to.rs`
in the tree,
and undoing a choice takes reverting its module,
its caller and its controls (or for the first,
leaving the link spelling to Git and saying so in `SPEC.md`).

### Group 120

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 41 to 98 (original lines 10884 to 10942).

What was picked is the `cargo-shadow` alpha.19 round's picks:
refuse any failed start beside a job with the tool's own words,
leave the call's own queued start job alone at that refusal,
delete the redundant `RunError::RouteRefused` arm,
name releases rather than branches in its two documents,
and keep the account gap open;
they stand merged (merge `035f83bbfd`) with `answered_about_the_slice` in
`package/cargo-shadow/cli/src/control_group_route_discovery.rs`,
and undoing one takes changing its code or package document sentence and its control.

### Group 121

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 99 to 145 (original lines 10943 to 10999).

What was picked is the lead `cargo-shadow` round's five picks:
the lead carries the file it was read from,
both paths print with `{:?}`,
every rule's prerequisites are read from both producers' shapes,
a token with only a trailing backslash is dropped,
and the dry-run sentence says the next run starts
where this one did;
they stand merged (merge `43456971c7`) in `package/cargo-shadow/cli/src/lean_build_trees/dependency_information.rs`,
`.../lean_build_trees/token_readings.rs` and `.../lean_idle_trees/idle_policy_and_verdicts.rs`,
and undoing one takes changing the printing or reading code,
its sentence and its control.

### Group 122

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 146 to 205 (original lines 11000 to 11081).

What was picked is the daily update round's picks for a machine with no machine-global toolchain and a
group that throws:
the skip is keyed on the plan,
it is `unchanged` plus one journal line with no notification,
absence is `FILE_NOT_THERE` with a new `removeFile` effect,
a throw lands nothing from the whole group,
two catches cover the snapshot,
and two sibling modules were split out at the line limit;
they stand merged (merge `965a19567f`) in `package/monorepo-task/core-exec/src/daily-update-run-steps.ts`,
`.../src/daily-update-checks-fixture-replies.ts` and `.../src/daily-update-file-absence.ts`,
with `package/monorepo-task/core-exec/README.md` lines 317 to 322 stating the skip,
and undoing a pick takes changing that code and its controls.

### Group 123

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 206 to 250 (original lines 11082 to 11148).

What was picked is the daily update's session-start picks:
the session-start hook over a Pi-side surface,
the hook reading the entry from the workspace's own path,
the install's report rethrowing a failure,
no marker for a deliberate `--no-enable`,
and a whitelist for the calendar reading;
they stand merged (merge `5604683bac`) in
`package/claude-code-plugin/session-start-housekeeping/README.md` lines 23 to 56 and
`package/monorepo-task/core-exec/src/daily-update-status.ts`,
and undoing one takes changing the hook,
its sentence or its record.

### Group 124

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 251 to 319 (original lines 11149 to 11236).

What was picked is the daily update status picks for a last failed run:
a never-run service speaks,
a failure is keyed on `ActiveState=failed`,
the manager's `pretty` timestamp prints verbatim,
the journal is bounded with `--invocation=`,
`ExecMainCode` is not read,
missing properties become an unread reason
or an optional clause,
service lines are not added when the timer read is unread or the timer unit is missing,
and the failed-run line says "Read why with:";
they stand merged (merge `ebe5ed0e20`) in
`package/monorepo-task/core-exec/src/daily-update-state-answers.ts` lines 211 and 241 to 252 and the
session-start README at line 51,
and undoing one takes changing its sentence,
state read or control.

### Group 125

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 320 to 374 (original lines 11397 to 11450).

What was picked is the wrapper's object-presence picks:
two asks rather than one sliced ask,
`GIT_NO_LAZY_FETCH=1` on the presence ask,
the bound left at 120 seconds,
a host-built test binary baked into the measurement image,
and the records in the package and `doc/troubleshooting/`;
they stand merged (merge `d41573306b`) with `GIT_NO_LAZY_FETCH` in the wrapper source and tests and the records at
`package/git-policy/cli/doc/object-database-and-a-reftable-ref-store.md` and
`doc/troubleshooting/git-rev-list-missing-print-costs-per-missing-object.md`,
and undoing one takes changing the code,
the measurement record or both.

### Group 126

Class:
`overtaken`,
`a pick with the veto open`,
`ask`,
`settled by a record`

Source lines:
`lines-10841-to-13138.md` lines 375 to 409 (original lines 11533 to 11600) and
`lines-13139-to-14739.md` lines 223 to 285 (original lines 14370 to 14458).

#### The 58 MiB output question and the `--max-warnings 0` gate question

Class:
`overtaken`

The whole tree of tracked Markdown and MDX was swept on 2026-12-15 (`doc/planning/repository-linter-stays-at-zero.md`
lines 588 to 702:
at `0159b734a0` the installed `0.5.2-alpha.32` reported 121,386 findings in those files,
including 103,551 breaks of this class,
and all were cleared;
the Rust doc comments followed
and no finding of either rule is left in a Rust file),
and the owner's answer of that day landed the sweep.
The 132,228 findings,
7,733 files and about 58 MiB of output that raised both questions no longer stand,
so the question of a cap or `--quiet` root tasks lost its state;
the sorting record moved the older copies of these two entries to overtaken for the same reason
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/entries-moved-out-classed-overtaken.md` lines 880 to 925).
`package/git-policy/cli/mise.toml` line 281 still passes `--max-warnings 0`,
and the class stays at `warn` in `monochromatic-lint.config.jsonc` lines 409,
489 and 531.

#### Whether the linter package gains a `SPEC.md`

Class:
`a pick with the veto open`

What was picked is no `SPEC.md` for `package/linter/monochromatic-lint`:
the class round and the
line-break fixer round both chose it (`lines-10841-to-13138.md` lines 375 to 409 and 410 to 461);
it stands today with the package holding `README.md` (3,663 lines) and no `SPEC.md`,
and undoing it takes writing a `SPEC.md` and making it the package's contract beside the README.

#### The quoted continuation question

Class:
`ask`

One boundary question comes from the alpha.28 second-pass read and is not settled by a record:
the quoted continuation line and a next line starting with `<` or `|`.
The README states what the code does there (lines 3135 to 3145),
and the tree was swept clean of the class's findings on 2026-12-15.

Question tool header:
`Quote breaks`

Context:
the class `markdown/semantic-line-breaks-at-no-boundary` reports a break only when joining its
two lines is one the shipped join's guards allow within the host line's 120 characters (predicate `B`
of `doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`).
A continuation line of a block quote is refused by that construct guard,
and so is a line that starts with `<` or `|`,
because a join would have to delete a marker
(`package/linter/monochromatic-lint/README.md` lines 3135 to 3145).
The proposal adds "every other guard is the shipped one" and the owner's answer of 2026-11-28 limits
the class to a break a removal can join
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 1528 to 1545).
Reporting these breaks needs a fix that deletes the marker,
which no release has
(`package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md` lines 1805 to 1831).
No record answers whether the owner wants them reported.

Options:

1.  Leave them out of the class,
    as today.
    The construct guard keeps refusing a quoted continuation and a next line starting with `<` or `|`,
    and predicate `B` leaves them unreported.
    It changes nothing;
    it stores nothing.
    Pros:
    the class reports only breaks the shipped join can repair (decision 4),
    so no reported break waits for a fix that does not exist.
    Cons:
    5,602 breaks whose next line opens a quote marker are counted at no boundary by the survey
    (`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`
    lines 463 to 477) and stay unreported.
2.  Report them in the class.
    The class stops being limited to breaks the shipped join's guards allow,
    and reporting them needs a fix that deletes the quotation or table marker,
    which no release has.
    It changes for good that the class's scope exceeds what the shipped join can repair.
    Pros:
    those breaks would become visible as findings.
    Cons:
    the finding would name work no fix in any release can do,
    and it departs from the owner's answer that the class reports only a break a removal can join.

Ranking:
Option 1 > Option 2,
because leaving them out delivers a class whose every finding the shipped fix can clear,
while reporting them delivers visibility only at the cost of findings no released fix can repair.

Source lines:
`lines-13139-to-14739.md` lines 223 to 285;
`package/linter/monochromatic-lint/README.md` lines 3135 to 3145;
`package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md` lines 1805 to 1831;
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 1528 to 1545.

#### Tag-like paragraph and abbreviation or ellipsis boundary

Class:
`settled by a record`

The record answers these two questions:
`package/linter/monochromatic-lint/README.md` lines 3120 to 3126 states that a line ending in `e.g.`,
`etc.` or `...` is a boundary for the class while `markdown/semantic-line-breaks` never breaks after one,
and lines 3140 to 3145 state that a paragraph that is one tag-like element is walked like any other
because the survey counted both kinds;
`package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md` lines 1832 to 1860
records that the proposal decides both and the code already agreed with it,
so no behaviour changed (the proposal's passages are
`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`
lines 455 to 461 and 463 to 477).

### Group 127

Class:
`settled by a record`,
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 410 to 461 (original lines 11661 to 11747).

#### Report nothing inside a fenced listing

Class:
`settled by a record`

The owner's answer of 2026-12-15 settles it:
`doc/decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md` lines 41 to 46 records that
the answer rejected a fenced-listing special case for the newer rule and left the older rule's own
fenced-listing special case as it was,
so `markdown/semantic-line-breaks` still reports nothing inside a fenced listing
(`package/linter/monochromatic-lint/README.md` lines 168 to 178;
merged as `c7f2eda61b`).

#### The other four picks

Class:
`a pick with the veto open`

What was picked is the line-break fixer round's other four picks:
write no `SPEC.md`,
run the URL and table controls under `--fix-content` too,
let the pipe table's red be a stand-in rewrite,
and keep the leading-space shape;
they stand merged (merge `c7f2eda61b`) and stated in `package/linter/monochromatic-lint/README.md` lines 2937 and 3164,
with no `SPEC.md` in the package,
and undoing one takes changing its code,
control or README sentence.

### Group 128

Class:
`a pick with the veto open`

Source lines:
`lines-10841-to-13138.md` lines 646 to 693 (original lines 12600 to 12664).

What was picked is the wrapper alpha.54 and alpha.55 reads' verdicts:
every stop names the lock it left gone,
the lock is read twice on a two-force run,
the bootstrap record's after-the-destroy stop is a new stop,
the two-force cleanliness refusal cites neither force count beyond the one that passes it,
the design doc's rounds 2 and 9 each gained a "Must also show" paragraph,
the five sentence builders moved
to `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/a_bound_slots_removal_sentences.rs`,
the guest's OpenZFS prefix stays,
and `SPEC.md` and `README.md` were edited;
they stand merged (merge `75f2a0e009`) and the entry records issues 6671,
6672 and 6674 closed as completed,
and undoing one takes changing its sentence,
code,
design paragraph or moved file back.

### Group 129

Class:
`a pick with the veto open`

Source lines:
`lines-13139-to-14739.md` lines 156 to 222 (original lines 13984 to 14086).

What was picked is that every link under `temporary-folder-links` stays in place and that a run's own
run folder keeps its long name,
with the README and the rules file saying a round's sockets belong under `$TMPDIR`;
it stands merged (merge `00b8578686`) in `package/pi-shared/subagent-driver/README.md` lines 5798 to 5824 and
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` lines 134 to 138,
with 3,081 run folders measured and the link path 57 bytes with `${HOME}` at its path on this workstation;
undoing the first takes a pruning mechanism for the links (the daily expiry of the tree can take an old link,
README line 5820),
and undoing the second takes a short run folder name and changing every reader of a run folder
by name over the existing folders.

### Group 130

Class:
`a pick with the veto open`

Source lines:
`lines-14740-to-16512.md` lines 172 to 238 (original lines 14923 to 15002).

What was picked is the alpha.29 linter round's seven picks:
the classifier moved to `package/linter/monochromatic-lint/src/closure_offline_answer.rs`,
phrase 2 keeps its skip verdict,
a "could not be made" message quotes the whole of cargo's message,
colour is handled by stripping ANSI escapes,
four earlier captures were replaced,
the default-custom-toolchain advice gained two remedies,
and four prose breaks on other rounds' lines were left;
they stand at the paths the entry names,
with no owner answer found in `doc/decision/`,
and undoing one takes changing the code,
capture or sentence back to the way not taken the entry names.
The entry's `--max-warnings 0` and whole-tree output questions stand with Group 126.

### Group 131

Class:
`a pick with the veto open`

Source lines:
`lines-14740-to-16512.md` lines 326 to 386 (original lines 15505 to 15576).

What was picked is the daily-update round's eight picks about Rust checks and timed-out check errors:
the rule that discovers a check by reading mise's JSON `run`/`shell` and following `mise run` once,
a command that compiles Rust and runs `tsc` counted as Rust,
the task name as fallback,
bounds kept at 30 minutes and 10 minutes,
one journal line per pass,
a fixture that records `kind` and `timeoutMs`,
issue text not changed to say a check was stopped,
and `compareOne`'s reasons rebuilt from a standing per side;
they stand in `package/monorepo-task/core-exec/src/daily-update-check-bounds.ts` lines 69 and 74,
`.../src/daily-update-check-before-update.ts` line 172 and `.../src/daily-update-package-check-types.ts`,
and undoing one takes changing the check's code,
journal line or fixture back.

### Group 132

Class:
`a pick with the veto open`

Source lines:
`lines-14740-to-16512.md` lines 473 to 531 (original lines 16112 to 16163).

What was picked is the alpha.30 linter round's six picks:
a text node inside an inline element or a link is markup when it holds no letter and words when it holds one,
the void list is taken from the standard with its fetch date and section,
an end tag counts only within the same paragraph,
a binary search per question replaces any cursor,
the fold answers sentence ends from text nodes only,
and the prose rewrap was applied by the linter fix;
they stand in `package/linter/monochromatic-lint/src/markdown_paragraph_prose.rs` with its controls in
`.../src/markdown_semantic_breaks_at_no_boundary_tests.rs` lines 505 to 537,
and undoing one takes changing the rule's reading,
its control or its README passage.
The class's other two questions stand with Group 126.

### Group 133

Class:
`ask`

Source lines:
`lines-1-to-2906.md` lines 175 to 196 (original lines 1536 to 1542).

Question tool header:
`Git AppArmor`

Context:
`/etc/apparmor.d/local/git` is present and names `stat` (for example `owner @{PROC}/@{pid}/stat r,`
at line 28) and no `cmdline` (`rg cmdline /etc/apparmor.d/local/git` prints no line).
A Git hook under the `git` AppArmor profile therefore cannot read any process's command line:
a real hook met `/proc/self/cmdline: Permission denied`,
`/proc/<ppid>/cmdline: Permission denied` and `/proc/1/cmdline: Permission denied`
(`doc/troubleshooting/apparmor-git-profile-denies-another-process-command-line.md` lines 22 to 24 and 59 to 67).
The merged control reads `stat` fields and does not need the line
(`doc/troubleshooting/apparmor-git-profile-denies-another-process-command-line.md` lines 140 to 142
and the entry).
The choice changes what confined Git children on this machine may read,
and the rule and reload need `sudo`,
so the coordinator loads it and never a round (lines 144 to 159).

Options:

1.  Leave the profile as it is.
    No line is added and nothing is reloaded;
    a Git hook keeps reading process facts from `stat` fields,
    as the merged control does.
    It changes nothing;
    it stores nothing.
    Pros:
    confined Git children cannot read any owned process's command line,
    and any test resting on the control works on another machine and in the gate's container.
    Cons:
    a Git hook that wants to read another process's command line keeps meeting the kernel's `EACCES`.
2.  Add `owner @{PROC}/@{pid}/cmdline r,` to the local file and reload the profile.
    The coordinating session puts the one line in `/etc/apparmor.d/local/git` and reloads it under `sudo`.
    It changes for good that every confined Git child on this machine may read every owned process's command line.
    Pros:
    the refusal ends and a hook can read the command line it wants.
    Cons:
    the reach is every confined Git child over every owned process's command line,
    more than naming a chain needs,
    and any test resting on it depends on a grant this repository cannot check
    on another machine or in the gate's container.

Ranking:
Option 1 > Option 2,
because leaving the profile keeps the reach at what a control needs without a new grant,
while adding the line delivers command-line reads only by giving every confined
Git child access to every owned process's command line.

Source lines:
`lines-1-to-2906.md` lines 175 to 196;
`doc/troubleshooting/apparmor-git-profile-denies-another-process-command-line.md` lines 22 to 24,
59 to 67 and 140 to 159;
`/etc/apparmor.d/local/git`.

### Group 134

Class:
`settled by a rule`

Source lines:
`lines-2907-to-5576.md` lines 286 to 322 (original lines 3360 to 3413).

Rule `SZ1` settles it:
a state nobody has met that loses nothing gets one stated sentence,
never a round,
so the guard leaves `/run/systemd/private` as it is and nothing is built (the session's
settlement of 2026-12-02T04:53:10-05:00,
recorded in the entry;
no run has met a connection of the wrapper to that socket and the file's own mode `srwx------` refuses this account).

### Group 135

Class:
`ask`

Source lines:
`lines-2907-to-5576.md` lines 816 to 852 (original lines 4034 to 4056).

#### Question: the client's interface-absent shape

Question tool header:
`Client shape`

Context:
IVPN's split-tunnel script builds its IPv6 chains in two shapes.
The wrong-interface shape is the one the package repairs;
the second shape is chains built with no interface at all,
which is the client's own blocking branch
(`package/firewall/ivpn-ipv6-rule-repair/doc/what-ivpn-writes-and-what-this-repairs.md` lines 105 to
123 and 269 to 271).
The repair leaves that shape as the client wrote it,
because rewriting it would decide the client's blocking policy,
which the owner's yes did not cover (entry lines 816 to 852).
The machine's chains read on 2026-11-29 held the wrong-interface shape,
not the interface-absent branch,
and the installed repair's passes have had nothing to do
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 813 to 860).
The choice changes whether the repair rewrites that second shape too,
and to what.

Options:

1.  Leave the second shape as the client wrote it,
    as today.
    A pass changes nothing where the nat chain names no interface at all,
    treating the client's interface-absent branch as legitimate.
    It changes nothing;
    it stores nothing.
    Pros:
    the repair never overrides the client's own blocking policy,
    and keeps to the scope the owner's yes covered.
    Cons:
    a machine holding the interface-absent shape keeps it as the client wrote it,
    and IPv6 stays blocked there if the client wrote that shape by mistake.
2.  Rewrite it to the interface-present shape naming the machine's IPv6 default route interface.
    The repair replaces the two drops and the fwmark DROP with the accepts naming the interface and
    adds the nat masquerade rule naming the interface,
    the shape steps 4 and 5 already repair to.
    It changes for good that the repair writes the client's chains from the blocking branch to the
    interface-present branch.
    Pros:
    a machine holding the interface-absent shape then gets the interface-present chains and
    IPv6 leaves by the physical link.
    Cons:
    it decides the client's blocking policy,
    which the owner's yes did not cover,
    and overrides a branch the client wrote on purpose.

Ranking:
Option 1 > Option 2,
because leaving it delivers the repair within the scope the owner's yes
covered without overriding the client's intentional block,
while rewriting it adds coverage only by deciding a blocking policy the yes did not cover.

Source lines:
`lines-2907-to-5576.md` lines 816 to 852;
`package/firewall/ivpn-ipv6-rule-repair/doc/what-ivpn-writes-and-what-this-repairs.md` lines 105 to 123 and 269 to 271;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 813 to 860.

#### Question: the unit's removal once the client quotes the interface word

Question tool header:
`Unit removal`

Context:
the package `package/firewall/ivpn-ipv6-rule-repair` is installed on this machine as a system timer and unit,
active and enabled,
and its passes have had nothing to do because the chains were
right when it was installed (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 813 to 860).
The package's document reads IVPN's script at tag `v3.15.15`,
where the call that hands the interface to `init_iptables` quotes neither word (`splittun.sh:387`)
(`package/firewall/ivpn-ipv6-rule-repair/doc/what-ivpn-writes-and-what-this-repairs.md` lines 1 to 14 and 160 to 170),
which is the defect this package stands in front of.
The README says to remove the unit once the client writes the chains right on a machine with no IPv6 route yet,
and that removing it leaves the client's chains as the client last wrote them and nothing
else behind (`package/firewall/ivpn-ipv6-rule-repair/README.md` lines 289 to 313).
The entry asks whether that removal is a fresh decision then or decided now.

Options:

1.  Decide the removal now,
    following the README's own condition.
    The unit is removed when a client release quotes the interface word,
    without another owner question.
    It changes for good that the removal condition is the package's own record.
    Pros:
    once the client fixes the script nothing here has anything to repair,
    and no further owner round is needed to remove a unit with no work.
    Cons:
    the owner does not weigh again at that moment whether anything remains to repair.
2.  Treat the removal as a fresh decision when the client's script starts quoting the interface word.
    The unit stays installed while the owner is asked;
    its removal follows the owner's word.
    It changes nothing now;
    it keeps the question open until the client changes.
    Pros:
    the owner decides the removal on the evidence of that moment.
    Cons:
    an extra decision and the unit staying installed on a fixed client until the owner answers.

Ranking:
Option 1 > Option 2,
because deciding now delivers a clean removal at the moment the package has nothing left to repair,
with nothing but the client's own chains left,
while a fresh decision delivers only another look at a state that needs no work.

Source lines:
`lines-2907-to-5576.md` lines 816 to 852;
`package/firewall/ivpn-ipv6-rule-repair/README.md` lines 289 to 313;
`package/firewall/ivpn-ipv6-rule-repair/doc/what-ivpn-writes-and-what-this-repairs.md` lines 1 to 14,
160 to 170 and 269 to 271;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 813 to 860.

### Group 136

Class:
`a pick with the veto open`

Source lines:
`lines-2907-to-5576.md` lines 990 to 1018 (original lines 4160 to 4169).

What was picked is the Dylint driver's first four picks:
the lock's dated name,
a toolchain file generated from the lock,
the lint task's own environment,
and the lint task warming the driver;
they stand built,
with `package/linter/monochromatic-lint-closure/rust-toolchain.toml` in the tree,
`chromapm:rust-toolchain-file` at `mise.toml` lines 742 to 750 and `warmDriver` in
`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts` lines 192 to 209,
and the decision record takes them with the owner's veto open at
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 388 to 413;
undoing one takes changing the decision record and removing its generator,
task environment or warm step with its control.
