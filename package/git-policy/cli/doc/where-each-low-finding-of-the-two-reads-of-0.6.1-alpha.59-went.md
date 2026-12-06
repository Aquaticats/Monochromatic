# Where each Low finding of the two reads of `0.6.1-alpha.59` went

Unapproved and non-final:
the owner declares completion.
This page follows the two second-pass reads of `0.6.1-alpha.59` of 2026-12-01
and gives every one of their Low findings one state:
done by a commit on `main`,
held by a round that runs,
covered by an open issue,
filed as a new issue,
or the owner's to decide.
It changes no code and no test.

## What was read

- The part about commits,
  pushes,
  merges and the rest:
  `package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-commits-pushes-merges-and-the-rest.md`,
  whose Low section is the heading "Low" at line 121.
- The part about the removal and what ends processes:
  `package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`,
  whose Low section is the heading "Low" at line 185.
- The plan that lays out the rounds:
  `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`.
- The tracker's own rules:
  `doc/agent/issue-tracker.md` and `doc/agent/triage-labels.md`.

Each read is a second pass by a reader of the coordinating session's own vendor,
not an independent review,
and each page says so itself.

## The count

Both pages were read whole and their Low findings counted from the pages:

- the part about commits,
  pushes,
  merges and the rest has thirteen,
  `L1` at line 123 through `L13` at line 198 of that page;
- the part about the removal has ten,
  `L1` at line 187 through `L10` at line 223 of that page.

That is 23 Low findings,
which is the count the handover's routing commit of 2026-12-01 names
(`74171c4454`,
"The 23 Lows of the two release reads had no round").
A `grep` of the two pages for the findings' own markers
(`^L[0-9]+\.` on the first page,
`^\*\*L[0-9]+\.` on the second) answers thirteen and ten,
which is how the count was taken.

## How each state was established

- **Done already**:
  a commit found with `git log --oneline monochromatic-git-policy-cli-v0.6.1-alpha.59..origin/main -- <the finding's path>`,
  then the file read at `main` to see what the commit left standing.
- **A round that runs holds it**:
  the plan's round sections were searched for the finding's file
  (`rg -n '<file name>' doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`),
  and each hit read to see what that round builds.
  Where a round changes a finding's file and its section does not say the finding's point,
  that is stated in the finding's own section.
- **An open issue covers it**:
  `gh issue list --state open --search <terms>` with terms from the finding's symptom and from its file names,
  two searches or more for every finding,
  and the terms are named in the finding's section.
  A hit was read with `gh issue view` before it was taken for covering.
- **A new issue**:
  filed with `gh issue create`,
  one defect or one piece of work each,
  the labels `needs-triage` from `doc/agent/triage-labels.md`,
  its facts read against `main` at `74171c4454` for each issue.
- **The owner's to decide**:
  a finding that is a choice and not a defect,
  quoted whole under its own heading.

Every line number this page gives was read at `main` on 2026-12-01,
at commit `74171c4454`,
whose date is `git log -1 --format=%cI`'s `2026-12-01T08:48:25-05:00`.
Line numbers in the two read pages are the reads' own and were not corrected,
because they describe the tree at the tag `monochromatic-git-policy-cli-v0.6.1-alpha.59`
and the pages are their readers' text.

The branch was made from `main` at `41558369ea`,
and `main` was fast-forwarded to `74171c4454` before any reading here.
`main` then moved twice while this round ran,
to `252ac5fe16` and then to `00b0573b04`,
and the round merged both:
`42cc0f4da0` and `a0b8d37689`.
`git log --oneline 74171c4454..00b0573b04 --` over each finding's path,
taken one path at a time,
answers nothing except for `README.md` and `SPEC.md`,
which the rounds about a copy's ceiling record and its recovery changed.
Those commits write the copy's own passages,
not the overlay bullet,
not the two function names,
and not the sentence about what a person reads,
so every finding stands as read;
the bullet moved from `README.md:8153` to `README.md:8172` with those edits,
and this page gives the number where it stands now.

## The part about commits, pushes, merges and the rest

### L1 at line 123: a command's reading of a push record, which cannot know what the service holds

State:
a new issue, 6805.

The read says the reading in `landing/push_record_waiting_for_its_programs.rs:171`
asks a static of whatever process calls it,
so in a command `waits` means only that the command lives,
and the line and the wake for that record are skipped on evidence the command cannot have.

Checked at `main`:
`service_push_programs_held_in_memory::held` reads a process-wide `Mutex` (`src/native/service/service_push_programs_held_in_memory.rs:332`,
`:381`),
`reading_of` still calls it (`push_record_waiting_for_its_programs.rs:171`),
and `queued_push_notices` still continues past such a record before the line and the wake
(`src/native/landing/service_handoff_push_notices.rs:436-439`).
Nothing from the tag to `main` changed the three files
(`git log` over them answers nothing).

Search terms:
`push record programs service memory` (found 6332,
which is about a record claimed before its wake arrives,
a different state),
`push_record_waiting_for_its_programs`,
`queued push notices line` (nothing).

Rounds:
the plan names none of these files,
so no round holds it.

### L2 at line 133: a push address below the worktree, and a link whose target is absent

State:
a new issue, 6806.

The read says `push_address_that_cannot_be_a_remote.rs:134` calls every address with no colon before a slash,
no leading `/` or `~` and no `..` "below the worktree",
and that a link or a mount point inside the worktree whose target is absent makes the module's claim
("no drive being mounted and no host coming back can put a repository there") false.

Checked at `main`:
`shape_of` reads the shape alone (`:134`),
and the claim stands at `:22-26`.
The file is unchanged since the tag.

Search terms:
`push address worktree symbolic link`,
`push_address_that_cannot_be_a_remote` (nothing).

Rounds:
the plan names no file of the push folder,
so no round holds it.

### L3 at line 140: a non-ASCII path printed as mojibake

State:
a new issue, 6807.

The read says `service_provision_the_line_a_program_that_is_not_the_install_says.rs:210` pushes `char::from(byte)` for each byte,
so a path with a character outside ASCII prints as Latin-1 mojibake.

Checked at `main`:
the same line,
unchanged since the tag.

Search terms:
`line printed mojibake non-ASCII path`,
`escaped path octal` (nothing).

Rounds:
the plan names no file of the service folder,
so no round holds it.

### L4 at line 144: the shell form for a control character, which the round on 6833 answered

State:
settled by a round,
on the coordinating session's pick under the owner's standing word on choices that destroy
nothing;
no decision of the owner's own,
and the owner's veto stays open
(`doc/handover/questions-for-the-owner.md`,
"Veto open:
a printed command is read the same by bash,
zsh,
ksh and fish").
The round measured the form in fish,
found it broke there,
and built one that bash,
zsh,
ksh and fish all read
(`doc/printed-words-read-the-same-by-four-shells-2026-12-01.md`).

The read,
quoted whole:

> L4.
> `worktree/shell_quote.rs` (unchanged this release) spells a control character or a byte that is not UTF-8 as `$'...'`.
> The login shell on this workstation is fish;
> the fish language reference (master,
> fetched with `gh` 2026-12-01,
> 2,179 lines) names no `$'...'` form,
> and says a variable name holds letters,
> digits and underscores,
> so such a printed command very probably errors there
> (not run in fish,
> so not verified).
> The module doc names bash,
> zsh and ksh,
> so this is a limit.
> No red needed beyond running a pasted `$'a\nb'` in fish.

Why that was a choice when the page was written,
and is a defect now:
the module doc stated the shells its form was for,
so the code and its own doc agreed,
and what was undecided was whether the wrapper's printed commands must work in the shell this workstation's account
uses or may be for the three the doc named.
The two ways and their costs stood under the heading "The choice this page leaves to the owner",
and the round on 6833 ran the word in fish,
which is what turned the undecided reading into a defect of the printed command.

Checked at `0.6.1-alpha.59`:
the module was unchanged since the tag,
and its doc still named bash,
zsh and ksh.

Search terms:
`shell_quote ANSI-C fish` (nothing).

Rounds:
the plan changed no file of the `worktree` folder;
the round on 6833 holds `worktree/shell_quote.rs` and settled this section.

### L5 at line 150: three limits with no measurement or decision, and one name that misreads

State:
two new issues,
6808 and 6828.

The read names `LEFT_OUT_RECORD_LIMIT` (1 MiB),
`LOOKS` (3),
`THE_KERNEL_S_COMM_LIMIT` (64),
and sets aside `CONTROL_PARK_CEILING` as test-only.

Checked at `main`:
`worktree_copy_stage_left_out.rs:69` is `1024 * 1024` with no measurement beside it,
and a read past it is a returned error (`:206`);
`worktree_removal_the_folder_a_removal_left.rs:122` is `3`,
whose doc reasons from two writers and cites nothing (`:106-116`);
`worktree_process_inside.rs:409` is `64`,
whose name is the kernel's limit while its doc says the value is this program's bound (`:400-408`).
All three files are unchanged since the tag.
`LOOKS` also stays `3` on the branch of the running round that changes that file
(`origin/fix/git-policy-cli-a-removals-look-at-the-name-it-freed-removes-only-what-this-wrapper-can-show-it-wrote-and-says-what-it-kept`),
so the round does not answer this.

Issue 6808 holds the two limits whose value needs a measurement or a decision.
Issue 6828 holds the name,
which needs neither:
it is a defect of the name alone,
and it was filed separately so that neither waits on the other.

Search terms:
`LEFT_OUT_RECORD_LIMIT`,
`limit cites no measurement or decision` (only 4389,
an unrelated page),
`kernel comm limit 64` (only 64,
an unrelated page),
`LOOKS removal folder a look finds` (6428,
about merging unrelated removal branches).

Rounds:
the plan's round B5 and the running round
`origin/fix/git-policy-cli-a-removals-look-at-the-name-it-freed-removes-only-what-this-wrapper-can-show-it-wrote-and-says-what-it-kept`
both change `worktree_removal_the_folder_a_removal_left.rs`,
and neither section states the bound's provenance;
the plan's own sections name no round for the two other files,
so no round holds this finding.

### L6 at line 159: the wait guard that proves proximity, not a bound

State:
a new issue, 6809.

The read says `source_guard/every_test_wait_is_bounded_scan_tests.rs:286` accepts a wait when one bound word stands one line above to two below,
so an unrelated `Duration` excuses a wait,
and the ledger is counted per file so a new unbounded wait in a listed file fails only when the file's count rises.

Checked at `main`:
`bounded_near` (`:286`) reads a window of one line above (`BOUND_WINDOW_ABOVE`,
`:89`) and two below (`BOUND_WINDOW_BELOW`,
`:85`) and answers true on any word of `BOUND_WORDS` (`:79-83`);
the planted control that pins this is `a_planted_wait_with_a_duration_the_scan_sees_is_not_reported` (`every_test_wait_is_bounded_tests.rs:633`);
`unexplained_by_the_ledger` counts per path and skips a file whose sites do not exceed its lines (`:402-406`);
the ledger is 780 lines,
which `wc -l` measures on the file.
The file is unchanged since the tag.

Search terms:
`every test wait is bounded` (6324 is about a death by a bounded line's own timeout,
a different control),
`test wait guard proximity` (nothing).

Rounds:
the plan changes no file of `source_guard`,
so no round holds it.

### L7 at line 167: which record a line about a second attempt shows

State:
a new issue, 6810.

The read says `worktree_copy_unfilled_record_second_attempts.rs:122` takes `records.first()` in record-name order as "the earliest",
though the names start with a random UUID.

Checked at `main`:
`second_attempt_of` takes `records.first()` (`:122`),
`records_of` walks `unfilled_names` (`:164`),
which sorts by name (`worktree_copy_unfilled_record_reading.rs:60`),
and the name is the journal's random identifier (`worktree_copy_journal.rs:189`).
The file is unchanged since the tag.

Search terms:
`unfilled record second attempt earliest`,
`worktree copy record holds less than source ignores` (nothing).

Rounds:
the plan names no file of `worktree_copying`,
so no round holds it.

### L8 at line 172: a stale `SQUASH_MSG` and a cherry-pick's message

State:
a new issue, 6811.

The read says `merge_second_pass_worktree.rs:321` writes the pass's lines when `a_merge_is_waiting`,
and that function counts a stale `SQUASH_MSG` (`merge_second_pass_message.rs:62`).

Checked at `main`:
the call (`:321`),
the file list (`merge_second_pass_message.rs:62`) and the predicate (`:263-267`) stand as the read describes,
and both files are unchanged since the tag.

Search terms:
`merge SQUASH_MSG cherry-pick message`,
`MERGE_MSG second pass lines`,
`merge pass lines commit message conflicts` (nothing).

Rounds:
the plan names no file of the `merge` folder,
so no round holds it.

### L9 at line 178: the whole `GIT_INDEX_FILE` read after a failed command

State:
a new issue, 6812.

The read says `merge_second_pass_worktree_watch.rs:134` reads the whole index,
up to a gibibyte,
to decide whether to say the pass is off.

Checked at `main`:
`the_named_index_holds_conflicts` (`:118`) calls `read_regular_file` with `INDEX_LIMIT_BYTES` (`:134`),
which is `1 << 30` (`:50`) with no measurement or decision beside it.
The file is unchanged since the tag.

Search terms:
`GIT_INDEX_FILE read whole`,
`index read conflict stages cost` (nothing).

Rounds:
the plan names no file of the `merge` folder,
so no round holds it.

### L10 at line 181: one spelling of the system bus socket

State:
a new issue,
6813,
which is also where the other reader's L9 went.

The read says `service/systemd_dbus_session_address.rs:45` compares the socket with one string,
so `/var/run/dbus/system_bus_socket` or a link to it passes.

Checked at `main`:
`is_the_system_bus` compares against `THE_SYSTEM_BUS_SOCKET` (`:30`,
`:45`),
and the file is unchanged since the tag.
The other reader's L9 names the same line and the same defect,
so one issue answers both findings and no second issue was filed.

Search terms:
`system bus socket var run`,
`systemd_dbus_session_address` (nothing).

Rounds:
the plan quotes this file in its third open point's cost (`:1491`) and changes it nowhere,
so no round holds it.

### L11 at line 185: a control that sleeps most of its command's own life

State:
an open issue covers it,
6479,
and a comment was added to it.

The read says `binary_support_observation_tests.rs`'s `a_bound_counts_from_the_commands_own_start`
has no clock and still sleeps 4.2 s of a 5.8 s command,
so a control thread delayed by more than 1.6 s fails it on correct code.

Checked at `main`:
`SPENT_BOUND_SECONDS` is 4 (`:135`),
the sleep is `spent_bound() + SPENT_OVERRUN` with `SPENT_OVERRUN` 200 ms (`:140`,
`:387`),
so 4.2 s,
and the command lives `spent_bound() + STILL_TO_RUN` (`:371`),
`STILL_TO_RUN` being half the bound less the overrun (`:152-153`),
so 5.8 s.
The file is unchanged since the tag.

Issue 6479 is titled "four binary controls fail on wall-clock bounds when the host is loaded"
and lists this control as "`support_observation::tests::a_bound_counts_from_the_commands_own_start` (19.8 s):
`the command ... was ended at its bound of 4s and not reaped within 5s`".
The comment added to it is the arithmetic of the 1.6 s margin,
which the issue does not hold,
with the read's page and finding named.

Search terms:
`a_bound_counts_from_the_commands_own_start`,
`wall-clock bounds when the host is loaded` (6479 in both).

Rounds:
the plan changes no file of the `binary` folder except its own guest arms,
so no round holds it.

### L12 at line 190: a README bullet and a control's doc against the code

State:
a new issue, 6814.

The read says README:8053 lists an entry of the checkout's own overlay as left out that the code,
the SPEC and a control all copy,
and that `landing/service_index_prestage_making_control_window.rs` says its point is "compiled into the release executable" where the read is not.

Checked at `main`:
the bullet stands at `README.md:8172`,
two bullets after the one that copies an entry of the walk's own mount;
`decide` answers `Copy` for the same mount id before it reads kinds (`worktree_copy_other_file_systems.rs:312`);
the control `a_file_of_the_checkouts_own_overlay_is_copied_though_it_answers_a_layers_device`
asserts `Verdict::Copy` (`worktree_copy_other_file_systems_tests.rs:252-267`);
the prestage file's line 14 says "compiled into the release executable",
while its own lines 15 to 17 say a release build holds no read of the variable,
and the switch's reader answers `None` without the feature.
Both files are unchanged since the tag.

Search terms:
`overlay layer left out README`,
`overlay entry left out another file system` (nothing).

Rounds:
the plan's round D2 changes `README.md`,
and its section says it builds "the documentation of every step the rounds above changed",
naming the order the removal takes,
the read it makes,
its hand-overs,
what a person reads and the statuses.
It does not state this bullet's point,
so the round does not hold this finding.
The plan names no round for `landing/`.

### L13 at line 198: the sentence for a session with no service and no manager

State:
a new issue, 6815.

The read says `landing/service_route.rs:323` builds `NoServiceAndNoManager` only where no session bus socket exists and nothing listens,
so the sentence's leading hypothesis (the descriptor limit) is unlikely in the state that reaches it,
and that the commit which wrote the sentence claims more than its own control shows.

Checked at `main`:
the branch is built at `service_route.rs:342` under exactly that condition,
the message leads with the program and the descriptor limit (`service_messages_of_no_service_and_no_manager.rs:57-66`,
`A_PROGRAM_THAT_CANNOT_LOAD` at `:40`),
and the `loginctl enable-linger` clause is its last.
`fdecbd65e3`'s message says the old platform sentence "sent a person with a manager after one",
and the control `a_service_program_that_cannot_load_is_named_with_the_program_and_the_limit`
(`binary/binary_fault_limits_tests.rs:1818`) starts a fixture's service with no manager to ask.
The module and its message are unchanged since the tag;
`service_route.rs` is unchanged too.

Search terms:
`enable-linger service manager sentence`,
`service manager no session bus sentence program cannot load` (nothing before this round's own issue).

Rounds:
the plan names no file of `landing/`,
so no round holds it.

## The part about the removal and what ends processes

### L1 at line 187: the command's own control-group read

State:
a new issue, 6816.

The read says `the_requesters_unit.rs:407-411` answers `None` on a failed or oversized `/proc/self/cgroup`,
and that the never-end set then has no reference group,
so the manager's group is not protected.

Checked at `main`:
`read_the_command_own_cgroup_path` answers `Option<String>` from a read with a bound (`:407-411`),
the set is built from it (`the_act_the_removal_asks_for.rs:222`),
and the root-of-the-hierarchy path is the only one that answers for a group (`the_never_end_set.rs:476-477`).
The file is unchanged since the tag.

The read also says "The design says a set that cannot be named is refused".
I looked for that sentence in
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md` (5,136 lines)
and in the package's own docs,
with `cannot be named`,
`set is refused`,
`never ends` and `spares`,
and did not find it.
The issue therefore rests on what the code does and says the design's own words were not found,
rather than quoting them.

Search terms:
`control group line cannot be read removal`,
`never end set own group` (nothing before this round's own issue).

Rounds:
the plan's round C5 changes `removal_entry.rs` and round C6 `removal_resume.rs`,
and neither states what a set that cannot be named does;
round C1 reads the path holders of the command's own namespace and must not change `the_requesters_unit.rs`.
No round holds it.

### L2 at line 191: a control-group path that climbs out of the root

State:
a new issue, 6825.

The read says the kernel prints `0::/../..` for a process outside the reader's control-group namespace,
which starts with a slash,
so `the_never_end_set.rs:453-455` reads it as a path below the root.

Checked at `main`:
`is_the_root_of_its_hierarchy` answers for a path of no component (`:431-433`),
`runs_in_the_units_cgroup` then answers yes for every path that starts with a slash (`:476-477`),
and `components_of` drops empty segments only (`:409-414`).
The file changed once since the tag,
in a docs-only commit (`984313a24c`),
and this rule is not what it touched.

Search terms:
`control group path root of its hierarchy`,
`cgroup path climbs out of the root`,
`never end set own group` (nothing before this round's own issue).

Rounds:
no round of the plan changes `the_never_end_set.rs`,
so none holds it.

### L3 at line 195: the receipt written in place, and the progress file named for it

State:
a new issue, 6817.

The read says the receipt and the lines are written in place rather than whole,
so a kill between the truncate and the write leaves an empty receipt,
that a second detached act overwrites the first act's lines,
and that no file under `forced-acts/` is ever removed.

Checked at `main`:
`write_one_text` opens with `truncate(true)` (`forced_receipt.rs:309`),
reached from `file_the_receipt` (`:195`) and `write_the_lines` (`:236`);
`LINES_SUFFIX` names the lines file (`forced_act_traces.rs:54`);
`rg` over `src/native` finds no removal of a `forced-acts/` entry.
The read's point about the module doc claiming a staging sibling and a rename was mended by `984313a24c`,
which made the doc say the write is in place;
the doc's reason beside it ("so a file under the clone's name is one whole answer") is what the writer does not give,
and the removal's module list still names a progress file a person reads
(`worktree_clone_forced_removal/mod.rs:208-209`,
where the file lives in the root-owned `/run/git-worktree-clone-mount-results`
(`clone_mount_receipts_folder_refusals.rs:25`).
So the finding is not done:
one of its three parts was mended and two stand.

Search terms:
`forced-acts receipt`,
`receipt written in place`,
`forced-acts receipt truncate empty`,
`receipt whole answer kill`
(nothing before this round's own issue).

Rounds:
the plan's round B5 changes `the_childs_act.rs` to file the report among the child's lines,
and round C7 changes the receipt's reader;
neither section states how either file is published or when it goes.
No round holds it.

Mended after this page,
in the branch `fix/git-policy-cli-issue-6817-the-receipt-is-written-in-place-and-called-one-whole-answer-and-the-removal-s-module-list-names`
(`205a00940d` and `5b8ce8f4fe`):
the answer and the lines are published by the crate's own replacing write,
which stages the bytes beside the name,
syncs them,
renames them over the name and syncs the folder
(`forced_receipt.rs`,
`replace_private_file`),
which is `SPEC.md:9567-9570`'s rule for this receipt grammar and what the filing did before `0b1f8f0121` dropped it;
the folder the act files in is made `0700` by the crate's own primitive;
the module doc and the two writers' docs state what the writer does and what a reader sees after a kill at the write;
and `worktree_clone_forced_removal/mod.rs:209` no longer names a progress file among what the child files.
A control stops a filing's write half way and shows the earlier answer and the earlier lines whole
(red on `main`,
where the name held a cut file of five lines where an answer needs fifteen).
The two things the read names that are about what the tool does are the owner's:
a second act replacing the first act's two files,
and nothing removing a `forced-acts/` entry.
The branch's report states each way and what it costs.
Issue 6822's fourth bullet holds the same progress-file claim in `SPEC.md:7353-7354`,
which this branch left to that issue.

### L4 at line 200: printed commands that name the slot unquoted

State:
a new issue, 6818.

The read says `the_childs_act.rs:188`,
`the_acts_shapes_and_endings.rs:417` and `the_failed_acts_receipt_sentence.rs:170,205`
print `git worktree remove {slot}` and `cancel-worktree-removal {slot}` bare,
where the same release quotes the slot elsewhere.

Checked at `main`,
each line read where it stands today:
`the_childs_act.rs:243`,
`the_acts_shapes_and_endings.rs:445` and `the_failed_acts_receipt_sentence.rs:170` and `:205`
still name `{slot}` bare inside a printed command.
The four files named as quoted (`worktree_clone_add_route/add_plan_stop.rs`,
`add_registration_lock.rs`,
`add_route_run_record.rs`,
`repair_report.rs`) are unchanged since the tag.

Search terms:
`unquoted slot printed command`,
`slot name unquoted shell word` (nothing before this round's own issue).

Rounds:
two rounds change two of the files this finding names:
round B4 changes `the_acts_shapes_and_endings.rs` and `the_failed_acts_receipt_sentence.rs`,
and round B5 changes `the_childs_act.rs`.
Neither section says its sentences are to be quoted:
B4 builds the three refusals' words about the state after the unmount,
and B5 files the removal's report among the child's lines.
So no round holds this finding,
and a round that adds a sentence to one of these files must quote the slot it prints.

The running round `origin/fix/git-policy-cli-the-removal-commands-a-foreign-volumes-report-prints-quote-the-operand-for-a-shell`
quotes a different set of lines:
`worktree_removal_goes_around_a_foreign_volume_reports.rs` prints `{quoted_operand}` on its branch,
and that round answers the read's M3,
which is about that file's operand.

### L5 at line 203: bounds with no measurement, and a scan that does not refuse

State:
two new issues,
6819 and 6820.

The read's L5 bundles two kinds of defect,
and each was filed once:

- issue 6819 holds the three bounds:
  `MAPPINGS_LIMIT` is 1 MiB (`the_tasks_a_holder_namespace_has.rs:79`) with no measurement beside it,
  `LINES_LIMIT` is 256 KiB (`forced_act_traces.rs:66`) with a reason the file's own 1,024-ending bound does not support,
  and `MOST_BLOCKERS_ONE_ACT_HOLDS` is 1,024 (`blocker_end.rs:72`) justified by the scan's detail bound while it also counts
  processes per namespace and holders in total.
- issue 6820 holds the sentinel:
  `the_scan_fell_short` (`the_scan_as_the_arm_asks_about_it.rs:131`) refuses for four kinds of incomplete read
  and not for `details-past-the-bound`,
  `mounts-past-the-bound` or `no-task-at-the-namespace-root`
  (their words at `clone_holder_scan/incomplete_reads.rs:50-56`).

Checked at `main`:
every value and cited line of this finding was read where it stands today.
`MAPPINGS_LIMIT`'s doc was rewritten by `984313a24c` to say the code refuses the act,
which mends the contradiction the read found between the comment and the code and leaves the missing measurement.
Nothing else of this finding was mended.

Search terms:
`MAPPINGS_LIMIT`,
`LINES_LIMIT forced act lines`,
`1024 holders one act`,
`scan fell short incomplete read`,
`control group path root of its hierarchy` (nothing on the first three before this round's own issues).

Rounds:
round C1 must not change `the_tasks_a_holder_namespace_has.rs` and round C2 must not change `blocker_end.rs`,
neither section mentioning their bounds;
no round changes `forced_act_traces.rs` or `the_scan_as_the_arm_asks_about_it.rs`.
No round holds either issue.

### L6 at line 209: tasks the weighing skips in silence

State:
a new issue, 6821.

The read says a namespace-link error (`:261-264`) and an unreadable control-group line (`:292-294`) skip the task,
so a holder can stay and no sentence says a task was skipped.

Checked at `main`,
where those reads now stand in `the_tasks_the_act_weighs.rs`:
the namespace-link error continues (`:286`),
the control-group read continues (`:315-317`),
and the two neighbouring cases refuse (`:258-275` for a blind record,
`:297-306` for an unreadable hold).
The trait's own doc now names both the skip and its consequence
(`the_tasks_a_holder_namespace_has.rs:233-240`:
"so a holder it could not read stays where it is and no sentence names it"),
which records the defect rather than mending it.

Search terms:
`weighing skips a task`,
`holder namespace mount table shared`,
`control group line cannot be read removal` (nothing before this round's own issue).

The search also found 6791,
"the holder scan reads no table for a task whose namespace link it is refused,
where that task's own mount table would name the copy".
It is a neighbouring defect and not this one:
6791 is about the scan in `clone_holder_scan/holder_scan.rs` refusing to read a table,
and this finding is about the act's weighing skipping a task it did try to read,
so neither issue covers the other and each names the other state.

Rounds:
round B2 adds controls for two of the weighing's refusals (a blind record read and an unreadable hold read)
and changes no release line;
its section does not state these two skips,
so it does not hold this finding.

### L7 at line 211: stale names and claims in the records

State:
a new issue, 6822.

The read names seven claims that no longer hold,
from `SPEC:7013` naming `weigh_the_holders` to `the_refusal_sentences.rs:6-7` repeating a line,
and the list of them in issue 6822 holds seven bullets,
though its opening sentence says nine.

Checked at `main`,
each claim read where it stands today:
`SPEC.md:7031` names `weigh_the_holders` and no source file defines it;
`README.md:3097` and `SPEC.md:7432` name `the_failed_acts_line_of_the_live_slot` and no source file defines it (both searched with `rg`);
`SPEC.md:7406-7407` says "receipts folder,
alone" where two files stand in `forced-acts/`;
`SPEC.md:7353-7354` and `worktree_clone_forced_removal/mod.rs:208-209` name a progress file the child publishes;
`README.md:3082` says a person reads the receipt and the plan,
where the reader also opens the lines file;
`make_the_childs_answer` binds the plan the child reread and the recorded ancestry to unused names (`the_childs_act.rs:474-475`);
`the_refusal_sentences.rs`'s module doc repeats a line at its head.

Issue 6822 carries this finding's body.
Its title is another finding's title,
posted by mistake when the issue was created,
and the round may not edit an existing issue's title,
so the comment on 6822 gives the title this body belongs to.

Search terms:
`stale names SPEC README weigh_the_holders`,
`the_failed_acts_line_of_the_live_slot`,
`progress file /run unprivileged child`,
`SPEC README function name gone` (nothing before this round's own issues).

Rounds:
round D2 changes `README.md` and `SPEC.md`,
and its section builds the words for the new order
(the read,
the two hand-overs,
what a person reads at each,
the statuses),
not the correction of a name that is gone;
round B5 changes `the_childs_act.rs` for the report and not for the reread's unused answer.
So no round holds this finding.

### L8 at line 216: a control whose verdict depends on where it runs

State:
a new issue, 6823.

The read says `a_holder_in_the_removal_s_own_group_takes_the_detach` (`the_holders_a_force_ends_tests.rs:234-290`)
gives its holder the fixture group `/a-fixture-group` while the set reads the runner's real `/proc/self/cgroup`,
so the control is green only where the runner's own group makes it so;
and that `the_child_takes_the_slots_claim_over_before_it_acts` holds the child's order by timing.

Checked at `main`:
the fixture task's line is written as `0::/a-fixture-group` (`the_holders_a_force_ends_tests.rs:494`),
the control requires the detach (`:234-293`),
and the set is built from the runner's own read (`the_act_the_removal_asks_for.rs:222`,
`the_requesters_unit.rs:407`).
The file changed twice since the tag,
in the round that corrected the hand-over line's reason,
which does not touch this dependence.

Search terms:
`forced act control verdict runner group`,
`control group line cannot be read removal`,
`never end set own group` (nothing before this round's own issue).

Rounds:
round B2 changes `the_acts_shapes_and_endings_tests.rs`,
`the_weighing_the_act_makes_tests.rs` and `the_tasks_the_act_weighs_tests.rs`,
and not this file;
no round changes `the_detached_child_tests.rs` except round B6,
whose section bounds the parent's wait
and says nothing about how this control reads the claim.
So no round holds this finding.

### L9 at line 220: the system-bus guard, one string

State:
a new issue,
6813,
with the other reader's L10.

The read says `service/systemd_dbus_session_address.rs:30-47` compares the path with one string,
so `/var/run/...`,
a dot-dot spelling and the manager's private socket pass.

Checked at `main`:
`is_the_system_bus` compares with one constant (`:30`,
`:45`),
and the file is unchanged since the tag.
The two readers' findings name one defect,
so one issue answers both.

Search terms:
`system bus socket var run`,
`systemd_dbus_session_address` (nothing).

Rounds:
no round of the plan changes this file,
so none holds it.

### L10 at line 223: a copied mount namespace read as another folder

State:
a new issue, 6824.

The read says `worktree_process_mount_namespace.rs:59-78` answers "its own namespace" when two tables share no mount number,
and that a namespace copied from this one has fresh numbers for every mount and the same directory,
so `worktree_process_inside.rs:318-337` lets the removal go past such a process.

Checked at `main`:
`stands_in_its_own_mount_namespace` compares the two sets of numbers (`:59-77`),
and the sweep uses it to go on past a process whose folder it cannot read (`worktree_process_inside.rs:330`,
whose comment says such a namespace's path "names a folder that has nothing to do with this worktree").
Both files are unchanged since the tag.

Search terms:
`mount namespace copy same folder`,
`holder namespace mount table shared` (nothing before this round's own issue);
`mount namespace copy same folder` also found 6791,
which uses this same comparison for the scan's refused-link case,
and that issue neither states this defect nor fixes it.

Rounds:
the plan changes neither file,
so no round holds it.

## The choice this page leaves to the owner

The part about commits,
pushes,
merges and the rest has one finding that is a choice and not a defect.
It stands under its own heading in that part.
It is L4,
the shell form for a control character.
The two ways the coordinating session can put it,
and what each costs:

- Support the shell this account uses:
  the quoting module gains a form fish reads for those bytes,
  which means a second spelling of the same rule and a control in fish;
  the cost is a second language in a module whose doc names three shells today,
  and a form the other three shells do not read,
  so the quoted word would have to be chosen per shell or made to read in all four.
- Keep the three shells and say so where a person meets it:
  the line a person reads says which shell the printed command is for,
  which costs a sentence in every printed command that carries such a word,
  and leaves a fish user pasting a command that errors.
- Run the pasted word in fish first:
  the read never ran it,
  and the fish reference it fetched only implies the error;
  a single run settles whether this is a choice about a shell the wrapper does not claim,
  or a command that breaks on the shell this account runs.
  The cost is a minute of work and the answer the other two ways wait on.

## What this page did not verify

- No test,
  build,
  binary or guest was run for any finding,
  and no finding was reproduced.
  Every statement about behaviour is a reading of the source at `main` or the read's own reasoning,
  and each finding's section says which.
- The kernel's behaviour the reads reason from was not probed:
  the mount numbers a copied namespace takes (the removal page's L10),
  a control-group path that climbs out of the root (the removal page's L2),
  and whether a descriptor limit alone keeps the service program from loading (the commits page's L13).
- Whether a control-group line can fail to be read on procfs at all (the removal page's L1).
- Whether fish is this workstation's login shell:
  the read says so and this page did not check the account's own record,
  because the choice it leads to does not turn on which shell is set,
  only on which shells the printed form must serve.
- Whether `LINES_LIMIT` can actually be reached by 1,024 endings:
  the page reports that the file's own reason and its own numbers disagree,
  and did not write a lines file to find out.
- The rounds named as running were read from `git branch --remotes` and from the plan's sections,
  not from a round's own report;
  whether a round finishes what it names is not something this page can see.

## What this page chose that the brief did not decide

- **One issue for two findings.**
  The two reads report the same system-bus defect (the first page's L10,
  the second page's L9),
  and one issue (6813) holds both,
  with both findings' text quoted in it.
  The way not taken is two issues for one defect,
  which would put the same work in the tracker twice.
- **Two issues for one finding.**
  The second page's L5 bundles limits whose provenance is missing with a sentinel that lets an incomplete scan through,
  and those need different work,
  so 6819 holds the bounds and 6820 holds the sentinel.
  The same was done for the first page's L5,
  where one clause is a name that misreads rather than a value with no measurement (6828).
  The way not taken is one issue per finding,
  which would put a code change and a naming change under one title.
- **An issue where the read asked for a documentation point.**
  The first page's L2 is called a documentation point by its own reader.
  It was filed as an issue rather than left to the owner,
  because the doc's claim is false about a case the code does not read,
  and a false claim is a defect of the doc whatever the retry does.
  The way not taken is to put it to the owner with the decision it follows;
  the issue says the decision decides the retry half and leaves the doc half to whoever writes it.
- **The reread's unused answer,
  recorded rather than filed alone.**
  The second page's L7 contains a code fact (the plan the child reread and the recorded ancestry are bound to unused names)
  beside eight documentation facts.
  It went into the documentation issue rather than an issue of its own,
  because one round would change that file for the report anyway (round B5).
  The way not taken is a separate issue for the unused binding,
  which would wait on a round that already opens the file.
- **The wrong title on 6822.**
  Issue 6822 was created with the title that belongs to the controls finding (6823),
  and the round may not edit an existing issue,
  so a comment on 6822 states the title its body belongs to.
  The way not taken is asking for the issue to be edited by whoever holds that authority,
  which the round's own rules forbid it to do.

## What this page did not run

- No build,
  test,
  lint of the wrapper,
  container or guest,
  and no `mise run` task of the package.
  The linter was run over this page alone,
  from the toolchain cache at `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`,
  with `--fix` once and then until it answered no finding,
  and pandoc rendered the page once.
  This page changes no code and no test,
  and nothing it says rests on a run of the wrapper.
- No machine was rented,
  no guest started,
  and no network address asked for.
- Nothing of this round is left running:
  the round started no process,
  unit,
  container or guest of its own,
  and every command it ran ended in its own scope.

## Open questions

- Whether the owner wants the printed commands to work in fish,
  and if so whether the second form is chosen per shell or made to read in all four.
- Whether a control-group line can fail to be read on procfs at all,
  which decides whether the refusal path the removal page's L1 names can ever run.
- Whether 6791's fix for the scan would also change what the act's weighing does with a refused namespace link,
  or whether the two stay separate.
