# The ZFS route's fourteen controls, shown red once, and doctor's two arms

Recorded 2026-12-04 on this round's branch,
whose name the round's own report holds.
Unapproved and non-final:
the owner declares completion.

## What this page holds

Three merges of 2026-12-04 each said,
in their own commit message,
which of their controls had a `PASS` line and no `FAIL` line in any kept log:
`2a0a2933ec` five,
`efe6496e4f` seven,
and `0902097df3` the two it edited.
That is fourteen controls.
A guard test proves nothing until it is shown failing without what it guards (`AGENTS.md`,
rule `GFP`),
so each of the fourteen was planted once,
run once,
and restored.
The two arms of `doctor`'s route section had no control at all,
and they have one each now.
This page is the record of those runs:
for every control,
the release behaviour it guards with the file and line,
the fault planted,
the log of the red run,
and the panic that run printed.
The next reader needs to plant none of them again.

## How a fault was planted, and why no commit holds one

Every fault was a copy of the pristine file,
planted as an **uncommitted edit in the rented machine's own checkout**,
`/home/ubuntu/git-policy-cli-rented/repository`:
the faulted copy was pushed to that machine's `/mnt/shared`,
a runner copied the tree's own bytes aside,
put the faulted copy in place,
ran that one control by its module path with `--no-fail-fast` under the environment the rented `test` action runs,
and put the tree's bytes back;
every log below holds its own `PLANTED:` and `RESTORED:` lines.
No fault was written into this worktree,
and no commit of this branch holds one.
In a worktree of this repository on this workstation every commit is published at once by the wrapper's commit service,
which is how the round before this one published its first planted fault and its revert before it could delete them;
so nothing here was committed.
A fresh `mvm exec` shell on the machine gets umask 002 where the action's own step script gets 022,
and the runner sets 022,
because a fixture's configuration is 0664 rather than 0644 otherwise and two of these controls would
then be red with nothing planted.
Appended 2026-12-04T22:52:21-05:00,
and corrected 2026-12-04T23:32:47-05:00 from what the reader of the merge `fe12bc9095` found:
the fixtures of the host controls write the mode the reader requires themselves,
so the runner's 022 is no longer what keeps those two controls green.
Two tests run one body,
each under one mask:
`worktree_clone_mount_handler::shutdown_unmount_mode::tests::a_fixture_configuration_under_the_usual_mask_is_read_by_the_pass`
under 022,
and `worktree_clone_mount_handler::shutdown_unmount_mode::tests::a_fixture_configuration_under_a_group_write_mask_is_read_by_the_pass`
under 002.
Two writers of the same kind still take the mode from the shell,
and no run has met either:
the guest arm in `src/native/binary/binary_zfs_step9_m_arms_tests.rs`,
which writes the installed configuration with no mode,
and the release code that writes the checkout record
(`src/native/worktree_clone_mount_handler/record_checkout_mode_record_file.rs`),
whose reader refuses a record another account could write.

The logs are kept with the round's report and expire with the round's private folder,
so the panic each holds is quoted here.

## The fourteen controls

### `the_route_section_is_printed_only_where_the_route_can_serve_the_checkout`

It lives in `src/native/health/doctor_tests.rs`.

It guards `host_route_section_with`'s `false => String::new()` arm (src/native/health/doctor.rs:649):
a checkout the ZFS clone route cannot serve gets no line of the route's section,
and one it can serve gets the whole section.

The fault planted:
the `false` arm answers the section instead of `String::new()`,
so a host whose checkout the route cannot serve reads the page.

Its red log is:

`red-f01-the-route-section-printed-only-where-it-can-serve-the-checkout.log`

That log's panic line is:

`panicked at src/native/health/doctor_tests.rs:1663:5:`

and the message its control printed begins:

`` assertion `left == right` failed: a checkout the route cannot serve reads no line about … ``

The log holds the whole sentence.

### `the_marker_names_the_route_after_the_command`

It lives in `src/native/machine_route_facts/the_route_section_tests.rs`.

It guards the text of `ROUTE_SECTION_MARKER` (src/native/machine_route_facts/the_route_section.rs:72),
the words every line of the section starts with:
doctor's own command,
then `zfs route:`.

The fault planted:
the marker loses the colon that ends it (`... doctor: zfs route`),
so the words no longer name the route after the command.

Its red log is:

`red-f02-the-marker-names-the-route-after-the-command.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_tests.rs:296:5:`

and the message its control printed begins:

`assertion failed: ROUTE_SECTION_MARKER.ends_with("zfs route:")`

### `the_removal_line_names_what_went_and_says_so_when_nothing_did`

It lives in `src/native/machine_route_facts/the_route_section_tests.rs`.

It guards `the_staging_forms_line`'s `if taken.removed.is_empty()` branch (src/native/machine_route_facts/the_route_section.rs:250),
the one line saying the store held neither known staging form so nothing was removed.

The fault planted:
that branch is inverted,
so an empty removal falls through to the line that names what went and no line says nothing did.

Its red log is:

`red-f03-the-removal-line-names-what-went-and-says-so-when-nothing-did.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_tests.rs:327:5:`

and the message its control printed begins:

`git monochromatic-git-policy-cli doctor: zfs route: the store held neither of the two kn…`

The log holds the whole sentence.

### `the_clone_group_s_absence_is_one_line_that_a_gathered_clone_removes`

It lives in `src/native/machine_route_facts/the_route_section_tests.rs`.

It guards `the_route_section`'s `if facts.route.clones.is_empty()` (src/native/machine_route_facts/the_route_section.rs:119),
the condition that prints the "gathers no managed clone's facts" line exactly
while this build's gather holds no clone.

The fault planted:
that condition is inverted,
so the empty group prints no line and a gathered clone would print the sentence about an empty one.

Its red log is:

`red-f04-the-clone-groups-absence-is-one-line-a-gathered-clone-removes.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_tests.rs:265:5:`

and the message its control printed begins:

`git monochromatic-git-policy-cli doctor: zfs route: the checks below were answered from …`

The log holds the whole sentence.

### `a_machine_at_the_design_s_state_prints_one_line_per_check_under_one_marker`

It lives in `src/native/machine_route_facts/the_route_section_tests.rs`.

It guards `the_route_section`'s `section.push_str(report.line())`
and `section.push('\n')` (src/native/machine_route_facts/the_route_section.rs:114 and :117),
which put each check's own line on a row of its own,
in the checks' order,
after the marker.

The fault planted:
the line feed after each check is not written,
so every check's line runs into the next one on a single row.

Its red log is:

`red-f05-a-machine-at-the-designs-state-prints-one-line-per-check.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_tests.rs:118:5:`

and the message its control printed begins:

`` assertion `left == right` failed: git monochromatic-git-policy-cli doctor: zfs route: th… ``

The log holds the whole sentence.

### `the_mode_answers_the_lines_the_pass_gives_it`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs`.

It guards `run_over`'s `Ok(lines.join("\n"))` (src/native/worktree_clone_mount_handler/shutdown_unmount_mode.rs:189),
the shutdown mode's whole answer being the pass's lines joined in the order the pass gave them.

The fault planted:
the lines are joined with a space instead of a line feed,
so the mode's answer is one row.

Its red log is:

`red-f06-the-mode-answers-the-lines-the-pass-gives-it.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs:152:5:`

and the message its control printed begins:

`` assertion `left == right` failed ``

### `the_mode_answers_the_refusal_the_pass_gives_it`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs`.

It guards `run_over`'s `pass.run(places)?` (src/native/worktree_clone_mount_handler/shutdown_unmount_mode.rs:188),
which hands a refusing pass's own sentence out unchanged.

The fault planted:
the refusal is wrapped in a sentence of the mode's own,
so the pass's words reach the journal buried under a word the pass never says.

Its red log is:

`red-f07-the-mode-answers-the-refusal-the-pass-gives-it.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs:169:5:`

and the message its control printed begins:

`` assertion `left == right` failed ``

### `a_boot_with_no_readiness_record_unmounts_nothing_and_says_why`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs`.

It guards `what_the_record_verified`'s `RecordStood::Nothing` arm (src/native/worktree_clone_shutdown_unmount_pass/the_boots_readiness.rs:175),
which answers `Verified::Nothing` for a boot that published no record,
so the pass reads no mount and its summary says no mount was unmounted and no durable intent was changed.

The fault planted:
that arm answers `Verified::Everything`,
so a boot that proved nothing is treated as one that proved the pool and the checkout and its summary becomes a count.

Its red log is:

`red-f08-second-plant-at-the-actions-umask-a-boot-with-no-readiness-record-unmounts-nothing.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs:193:5:`

and the message its control printed begins:

`and it says what that cost, and this one is shutdown-unmount in boot the-boot-this-contr…`

The log holds the whole sentence.

### `a_configuration_that_cannot_be_used_is_the_modes_refusal`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs`.

It guards `read_the_names`'s refusal sentence (src/native/worktree_clone_shutdown_unmount_pass/shutdown_unmount_turn.rs:165),
which turns a configuration the boot pass could not have used into a refusal that says no mount was unmounted
and no durable intent was changed.

The fault planted:
the sentence is dropped,
so the refusal reaches the journal without saying what the shutdown cost.

Its red log is:

`red-f09-second-plant-at-the-actions-umask-a-configuration-that-cannot-be-used-is-the-modes-refusal.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_mode_tests.rs:218:5:`

and the message its control printed begins:

`the refusal says what it cost, and this one is the clone-mount configuration /home/ubunt…`

The log holds the whole sentence.

### `a_store_that_is_not_there_answers_the_same_refusal_twice`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls_tests.rs`.

It guards `StoreOpenedWhenRead::recorded`'s memoised open (src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls.rs:82),
which opens the identity store once for the whole pass and answers
that one opening's refusal to every later ask instead of opening again per mount.

The fault planted:
the memo is a fresh one per call,
so every ask opens the store folder again.

Its red log is:

`red-f10-the-store-opened-once-answers-the-same-refusal-twice.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls_tests.rs:73:5:`

and the message its control printed begins:

`` assertion `left == right` failed: the store is opened once, so both asks answer its one … ``

The log holds the whole sentence.

### `a_device_that_could_not_be_opened_answers_its_refusal`

It lives in `src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls_tests.rs`.

It guards `DeviceOpenedWhenAsked::live_guid`'s memoised open (src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls.rs:126),
which opens `/dev/zfs` once and answers the open's own refusal for every GUID asked of it.

The fault planted:
the memo is a fresh one per call,
so every GUID ask opens the device again and the answer is the real open's rather than the one the pass kept.

Its red log is:

`red-f11-the-device-that-could-not-be-opened-answers-its-refusal.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/shutdown_unmount_live_calls_tests.rs:109:5:`

and the message its control printed begins:

`` assertion `left == right` failed: the refusal is the open's own ``

### `the_shutdown_unmount_row_says_what_the_mode_does`

It lives in `src/native/worktree_clone_mount_handler/handler_mode_arguments_tests.rs`.

It guards the `shutdown-unmount` row of the usage text (src/native/worktree_clone_mount_handler/handler_mode_words.rs:114),
which says the mode unmounts the mounts this boot verified with readiness withdrawn first
and never says this build refuses it.

The fault planted:
the row loses `readiness withdrawn first`,
so the order the design fixes is not named.

Its red log is:

`red-f12-the-shutdown-unmount-row-says-what-the-mode-does.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/handler_mode_arguments_tests.rs:515:5:`

and the message its control printed begins:

`and names the order the design fixes:   shutdown-unmount     unmounts the mounts this bo…`

The log holds the whole sentence.

### `a_boot_with_no_probe_record_publishes_no_readiness`

It lives in `src/native/worktree_clone_mount_handler/boot_reconcile_mode_tests.rs`.

It guards `prepare`'s `read_probe_standing(probe_record)?` (src/native/worktree_clone_mount_handler/sweep_preconditions.rs:268),
the read that refuses a boot with no start-probe record before the reconciliation opens a device
or publishes this boot's readiness.

The fault planted:
the standing is stated as `Passed` instead of being read from the record,
so a boot that never probed walks on to the device.

Its red log is:

`red-f13-a-boot-with-no-probe-record-publishes-no-readiness.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/boot_reconcile_mode_tests.rs:109:5:`

and the message its control printed begins:

`the refusal is the record's own: checkout propagation: already-private for /home/ubuntu/…`

The log holds the whole sentence.

### `a_boot_with_no_probe_record_is_refused_before_the_device`

It lives in `src/native/worktree_clone_mount_handler/attaching_sweep_mode_tests.rs`.

It guards the order of `run_at_with_the_step`:
`prepare` (src/native/worktree_clone_mount_handler/attaching_sweep_mode.rs:165) runs
before `ZfsDatasetReader::open` (:167),
so a sweep on a boot with no probe record refuses with the record's own words before it opens the device.

The fault planted:
the device is opened first and the record read after it,
so the refusal names the device instead of the record.

Its red log is:

`red-f14-a-boot-with-no-probe-record-is-refused-before-the-device.log`

That log's panic line is:

`panicked at src/native/worktree_clone_mount_handler/attaching_sweep_mode_tests.rs:154:5:`

and the message its control printed begins:

`the refusal is the record's own: checkout propagation: already-private for /home/ubuntu/…`

The log holds the whole sentence.

## The two arms of doctor's route section

Both are in `src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs`,
and both take the package's own seams:
a fixture's places and a scripted pool for the gather,
and the facts as a value for the section,
so neither reads this machine's `/dev/zfs`,
`/run`,
store or configuration file.

### `the_section_says_what_a_machine_where_nothing_of_the_route_is_configured_has`

It lives in `src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs`.

It guards the whole section `the_route_section` prints for the facts of a ZFS host
where nothing of the route is configured,
one entry per line,
which is what a person on this workstation reads today (src/native/machine_route_facts/the_route_section.rs:106 to :122).

The fault planted:
the marker line loses the words that say what the lines below it are,
so the section's first row no longer says how the answers were gathered.

Its red log is:

`red-f15-the-section-a-machine-where-nothing-is-configured-prints.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs:256:5:`

and the message its control printed begins:

`` assertion `left == right` failed ``

### `a_layout_the_gather_cannot_name_is_one_line_naming_the_file_and_the_cause`

It lives in `src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs`.

It guards `the_one_line_of_a_refused_gather` (src/native/machine_route_facts/the_route_section.rs:172),
the one line the refused arm of the section prints:
the marker,
then the gather's own sentence naming the file and the cause.

The fault planted:
the line keeps the marker and drops the gather's reason,
so a person whose configuration file could not be named is told no check could be answered and nothing else.

Its red log is:

`red-f16-a-layout-the-gather-cannot-name-is-one-line-with-its-reason.log`

That log's panic line is:

`panicked at src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs:306:5:`

and the message its control printed begins:

`the line carries the gather's own reason: git monochromatic-git-policy-cli doctor: zfs r…`

The log holds the whole sentence.

## The control that was mended, and what proves the mend

`a_store_that_is_not_there_answers_the_same_refusal_twice` stayed **green** with the store's memo taken out,
because two reads of one absent folder answer the same words either way:
`f10-the-control-before-the-mend-with-the-memoisation-gone-stayed-green.log` holds its `PASS` line with
that fault planted.
The control now makes the folder between the two reads,
at the store's own mode,
so a second open answers the root-control refusal;
with the memo gone the two answers differ and the control fails,
which is the red log named beside it above.

## Where the words of the unconfigured section came from

The expected text of the first of the two new controls was written into its file by a script
that read the failing run's own left-hand value,
with the fixture's folder,
whose name holds the test process's number,
replaced by `<the fixture>`.
The run it was taken from is `new-controls-second-run-placeholder-expected-text.log`.

Unapproved and non-final:
the owner declares completion.
