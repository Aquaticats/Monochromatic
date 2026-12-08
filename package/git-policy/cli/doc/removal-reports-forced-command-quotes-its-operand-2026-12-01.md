# The removal reports' forced command quotes its operand

Round started 2026-12-01T06:19:07-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing in this document was reviewed by anyone but this round,
and its own second pass would be the same vendor's.

A sentence that names a file under `keep/` points at the fuller record in the round's own scratch folder,
which expires a day after its last change,
so every fact this record needs from one of those files is quoted here as well.
What is open at the time of writing is named in "What is open" at the end.
Every step below is filled in as it is done,
so a run that ends early leaves this record true.

## The subject

`package/git-policy/cli/src/native/worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs`
printed `git worktree remove --force {operand}` at four places,
with the operand the person typed formatted in bare.
A worktree whose name holds a space,
a quote or a line break then pasted as a different command than the sentence promised,
and the pasted command is a forced removal.

The mending rule is the repository's:
"Text crossing syntax boundaries obeys destination grammar:
 encode at final interpolation" (`AGENTS.md` rule `SYB`).

## Step 1: how `f8b4133855` quoted, and which guard lists the places

That merge is `0acec2725e` (2026-11-30T06:05:50-05:00,
`git log --format=%cI`) landed beside the earlier read's F4,
and it mended 34 source files through 75 calls to `crate::shell_quote::shell_quote(&[u8])`
(`package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
"The alpha.58 second pass:
the commands a printed line tells a person to paste").
That one function decides the quoting for the whole crate:
a value whose every byte a shell leaves alone stays bare;
anything else goes in single quotes with each single quote spelled `'\''`;
a control character or a byte that is not UTF-8 is spelled in the `$'...'` form.
Its own account of the search reads:
"The search reads every release source under `src/native` (files not ending `_tests.rs`),
takes each backtick-delimited segment whose first word is a program ...,
and keeps the segments that interpolate a value".

No guard lists the places.
That is measured,
not recalled:
`rg -l shell_quote src/native/source_guard` finds the name in two files,
`items_nameable_from_outside_release.txt` and `test_waits_not_yet_bounded.txt`,
both bare lists of names,
and in no test;

A note of 2026-12-08 records that the ledger is a folder of files now,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so the reading this paragraph reports was made on the one file that stood then
(see `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).
`rg -l commands_a_line_prints src/native` names only `testing/a_printed_command_and_its_words.rs`,
its own controls,
and `worktree_copying/a_worktrees_cleanliness_sentence_tests.rs`.
So the class was enumerated once by a scratch script,
the script expired with the scratch folder,
and nothing in the repository rechecks the class today.
That is why this file could stand in neither of the two groups the round reported:
the 66 it quoted,
and the 34 it listed as bare behind the layout rule
(`release-pass-findings-2026-11-27.md`,
"The eight folders the layout rule closes,
which is what is left").

Why this file escaped,
as far as the sources still let anyone say it:
its four commands interpolate a bare `&str` named `operand`,
with no path operation on the value inside the command.
The value's own derivation,
`request.plan.operand.to_string_lossy()`,
sits one file away at `worktree/worktree_remove_around.rs:194`,
where no command is printed.
Every site the round mended formats a path expression into the command at the site itself
(a path's `.display()`,
a `Path` passed along,
or a `shell_quote` call),
so a search keyed on a path expression inside a backticked command matches this file nowhere.
The round's file list in that record reaches 31 files
(`grep -oE '`[A-Za-z_/]+\.rs`'` over its own list,
sorted and counted) and none of them is this one.
The file is not one of the eight the layout rule closes either,
so it was never in the group the round said it could not mend.
This paragraph is a reconstruction from the sources:
the script is gone,
so nothing in the record says whether it listed the site and the list was read past,
or never matched it.

What is not in doubt:
the four lines stood in the file the round read.
`git show 0acec2725e^:` with that file's path after it prints them at lines 205,
213,
225 and 232,
the same lines the second-pass read names,
and the file was created by `d9c96d2b06` (2026-11-26T20:57:30-05:00),
four days before the quoting round.

## Step 2: the four places mended, and every other bare path or operand found

### The mend

The value is the operand the person typed,
which is a path,
so the report takes it as one rather than as text:

- `refused_beside_a_volume_report` takes `operand: &Path` instead of `operand: &str`;
- the function quotes it once,
  at the top,
  through the file's own helper,
  `quoted(path)`,
  which is `crate::shell_quote::shell_quote(path.as_os_str().as_encoded_bytes())`;
- the four format strings take `{quoted_operand}` from a variable with that name,
  so a later caller cannot pass the path itself without the name saying so;
- its one production caller,
  `worktree/worktree_remove_around.rs:194`,
  now passes `Path::new(request.plan.operand.as_os_str())` where it passed
  `request.plan.operand.to_string_lossy().as_ref()`.

Why a path and not the lossy text:
`to_string_lossy` replaces every byte that is not UTF-8 with U+FFFD before the report sees it,
so a worktree whose name holds such a byte printed a name that is not the one on disk,
and no quoting of that text can bring the byte back.
Passing the operand's own bytes prints `$'work-\xff'`,
which a shell reads back as the five bytes of the path.

What one line prints for each awkward operand,
in the order the control tries them
(`HOSTILE_VALUES` and `HOSTILE_BYTES` of `testing/a_printed_command_and_its_words.rs`):

- `a path with a space` prints `'a path with a space'`;
- `it's` prints `'it'\''s'`;
- `a "double" quote` prints `'a "double" quote'`;
- `a line\nbreak` prints `$'a line\nbreak'`;
- `work-\xff` prints `$'work-\xff'`.

A value of only bytes a shell leaves alone stays bare,
which is why `../topic` prints exactly as it did,
and the controls the file and the executable's target already had still read the same lines.

### What the mend does not reach: a leading dash

`shell_quote` leaves `-rf` bare,
so the line prints `git worktree remove --force -rf`,
and Git reads that as an option although the shell hands it over as one word.
The control proves which words reach the program,
not what the program does with them,
so it passes for `-rf` while the pasted command still does something other than the sentence says.

Measured,
not reasoned,
in a throwaway repository under this run's scratch folder
(`keep/leading-dash-operand-probe.txt`):

```console
$ git worktree remove --force -- -rf
fatal: '-rf' is not a working tree
$ git worktree remove --force -rf
error: unknown switch `r'
usage: git worktree remove [-f] <worktree>
```

So `--` before the operand does end the options,
and the four lines could be mended by printing `-- {quoted_operand}`.
That changes what every such sentence of this crate says,
here and at the 66 sites the earlier round quoted,
and the brief did not take it,
so it is left open and named in "What is open".

### The search for every other bare path or operand

The earlier round's script expired with its scratch folder,
so this round wrote its own,
and its numbers are what follow,
not a reproduction of the round's (609 segments,
212 interpolating,
66 quoted,
34 bare).

`find-bare-command-operands.ts` reads every `.rs` file under `src/native` that is not `*_tests.rs`,
takes each segment between two backticks on one line,
keeps those whose first word is a program from a named list of 35,
and prints those that interpolate a `{...}` value.
Two runs are reported,
because the merge in "Step 5" changed the tree.

Before the mend,
on the tree this branch started from (`dd54fefee7`),
the script printed 2,620 files,
72,241 backticked segments,
3,120 that open with a program word,
234 of those interpolating a value,
and 146 of the 234 whose value is not named `quoted...` or `quoted_...`.
Of those 146,
seven sit in a doc comment,
which is a pseudocode illustration and never text this crate prints,
and fifty are in the eight folders the layout rule closes
(`rust/folder-uses-links`;
`release-pass-findings-2026-11-27.md`,
"The eight folders the layout rule closes,
which is what is left"),
which this round leaves bare as the earlier one did:
a folder with no `uses` link cannot reach `crate::shell_quote`,
and the allow list may only lose entries.
The 89 that remain were each read at its call site,
and `classify-rows.ts` counts them from the list of places I read:
33 are already quoted,
41 interpolate a value that is no path and no operand a shell could split,
and 15 print a path or an operand bare,
four of which are this round's own.

After the mend and the merge,
on the tree at `a6df40f639`
(which merges `origin/main` at `23265e2b06`),
the same script printed 2,626 files,
72,351 segments,
3,123 that open with a program word,
237 interpolating a value,
and 145 whose value is not named quoted.
Of those,
seven sit in a doc comment,
fifty-two in the eight folders,
and the 93 that remain read as 34 already quoted,
41 with a value that is no path,
and 11 bare,
none of them this round's.
Later merges move these places:
the four this round mended left the list because their value is now named `quoted_operand`,
and the merge moved two of the bare ones from line 417 to 443 and from 188 to 201.

Already quoted,
by the quoter or by a helper that calls it,
the 34 of the merged tree:
`invocation/entry.rs:794`,
`:939`,
`invocation/entry_run_forwarded_actions.rs:71`,
`landing/service_index_reclaim.rs:399`,
`:447`,
`:485`,
`landing/service_land_reference_lock.rs:270`,
`landing/service_replay.rs:113`,
`:120`,
`landing/the_clause_a_commit_no_reference_proves.rs:30`,
`merge/merge_isolation_carry_kept_path.rs:355`,
`:361`,
`merge/merge_isolation_carry_notice.rs:158`,
`:175`,
`merge/merge_isolation_carry_write_failures.rs:82` (two commands in one segment),
`merge/merge_isolation_kept_copies_decisions_outcomes.rs:171`,
`process/pid_namespace.rs:400`,
`repair/package_repair_toolchain_copy_removal.rs:420`,
`subvolume/subvolume_remove.rs:78`,
`worktree_clone_add_route/add_registration_lock.rs:101`,
`add_route_run.rs:254`,
`add_route_run_record.rs:113`,
`worktree_clone_link_repair/repair_report.rs:289`,
`worktree_clone_forced_removal/the_refusal_sentences.rs:269`,
`:341`,
`worktree_copying/worktree_copy_interrupted_add_settlement.rs:213`,
`:318`,
`:537`,
`worktree_copying/worktree_copy_owed_copy_notices.rs:133`,
`worktree_copying/worktree_copy_unfilled_record_notices.rs:66`,
`worktree/worktree_clone.rs:222`,
`worktree/worktree_removal_held_commits_words.rs:211`,
`worktree/worktree_slow_route_unclean.rs:56`.

A value that is no path and no operand a shell could split into two words,
each with the reason read from its own source:
a commit id
(`landing/service_messages.rs:350`,
`merge/merge_isolation_apply_findings.rs:214`,
`merge/merge_isolation_recovery_cleanup.rs:273`,
`merge/merge_isolation_recovery_notice.rs:91`);
an object id and a variable's own name
(`merge/pull_untracked_paths_in_the_way_words.rs:112`,
`:129`,
`:164`);
a subcommand word
(`worktree/worktree_slow_route.rs:261`,
`invocation/entry_zfs_slot_commands.rs:287`,
`:313`,
`invocation/entry_zfs_slot_commands_the_unread_place.rs:128`);
the words of a Git command the crate ran and now quotes back
(`worktree/worktree_clone_partial.rs:456`,
`worktree/worktree_dirty_restore_stage_git_questions.rs:132`,
`worktree/worktree_snapshot_source_changed_paths.rs:211`,
`:214`,
`:216`,
`:224`,
`worktree_clone_add_route/add_source_the_restore_cannot_prove.rs:228`,
`:231`);
a unit name or unit instance the crate composes
(`foundation/what_a_fold_says_to_a_person.rs:55`,
`invocation/management_service_settle_earlier_batches.rs:181`,
`:186`,
`service/service_provision_earlier_service_retirement.rs:239`);
a constant the crate declares
(`repair/package_repair_cargo_lock.rs:199`,
`:209`,
`:219`,
`:231`,
`:237`,
`:251`);
a configuration variable's name
(`repo_read/git_system_config_asking.rs:50`,
`:63`,
`:69`);
a property name from a list the crate declares
(`worktree_clone_mount_protocol/local_user_property.rs:90`);
a user name
(`checkout_underlay_entry/underlay_entry_verdict.rs:81`);
a host name,
with every byte a host name cannot hold dropped before it is printed
(`lfs/lfs_pre_push_host_key_refusal.rs:317`);
the words after `ssh`,
which are several on purpose
(`invocation/typed_network_command_relay/the_sentence_after_the_refusal.rs:156`,
`:161`).

Where one of those reasons was itself a reading rather than a lookup,
the reading is written beside it in `keep/not-a-bare-site-that-looks-like-one.txt`,
with the line of source each rests on.

Bare,
in the merged tree:
11 printed commands at 7 places,
none of them this round's,
all of which this round leaves open.

- `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:443`:
  `git worktree remove {slot}` and `git monochromatic-git-policy-cli cancel-worktree-removal {slot}`,
  with `slot = request.slot`,
  a `&str`
  (`worktree_clone_removal_proof_and_plan/removal_entry.rs:126`,
  "The slot the removal is about";
  `:117`,
  "the slot's name is the key of the add's binding").
  That folder already reaches the quoter,
  so the mend is one call at each format argument.
- `worktree_clone_forced_removal/the_childs_act.rs:201`:
  `git worktree remove {slot}`,
  the same value and the same mend.
- `worktree_removal_deferred_origin_check/origin_refusal_words.rs:167`,
  `:174`,
  `:184`:
  five `zfs` reads whose dataset or snapshot name is printed bare,
  `zfs get -H -o value defer_destroy {origin_snapshot}`,
  `zfs holds {origin_snapshot}`,
  `zfs list -H -o name,guid,createtxg {name}` and `zfs get -H -o origin {other}`.
- `worktree_clone_add_route/add_preflight.rs:309`:
  `zfs get mountpoint,canmount,setuid,devices {container}`.
- `worktree_clone_add_route/add_route_steps.rs:219`:
  `zfs get mountpoint {container_dataset}` and `zfs inherit mountpoint {name}`.

Two more bare rows arrived with the merge inside a folder the layout rule closes,
`worktree_clone_removal_proof_and_plan/removal_stop_sentences_for_the_holders.rs:68`
and `:100`,
each a `cancel-worktree-removal {slot}`;
they are in the group this round does not touch for the reason above.

The three `git worktree remove` sentences are the same defect as the four this round mends,
and are what a later round should take first:
each is one quoting call at the format argument,
and the control this round wrote works for them with `request.slot` in place of the operand.
That a slot's name can hold a space is not measured here;
it follows from the slot naming the worktree's folder
and from a person being able to add a worktree at any path,
and it is a reading of the sources,
not a probe.
Left unmended because the brief names four places and says to list what else is found,
and a change to those files would be mine to justify beyond this task.

The six `zfs` reads are a different subject:
a dataset or a snapshot name is a name in the pool's namespace,
and whether such a name may hold a space is settled by neither this crate's sources nor anything this round read,
so they are named as places whose quoting is unverified rather than as proven defects.
No probe of them is possible here:
they need a pool,
and this round runs none.

## Step 3: the control, red first

The control is `every_way_on_a_refusal_offers_keeps_the_operand_as_one_word`
in `worktree/worktree_removal_goes_around_a_foreign_volume_tests.rs`,
added in `8e9446e8bd`,
before any line of the mend.

What it does,
for each value and each of the four states of the tree that word such a sentence:

- calls `refused_beside_a_volume_report` with the value as the operand;
- takes the command out of the printed line with `command_of(line, "git worktree remove --force")`,
  so it judges the bytes a person copies rather than a command the control composed;
- parses that text with `expect_words`,
  which is `the_words` of `testing/a_printed_command_and_its_words.rs`:
  a parser of the shell's own word rules,
  proved against a real `bash` by that module's own control
  (`printf '%s\0' <quoted>`,
  so the value is never run),
  and made to refuse an unquoted `$(`,
  a backquote,
  `;`,
  `|`,
  `&` and `$`;
- compares the words with `git`,
  `worktree`,
  `remove`,
  `--force` and the operand as one word of exactly the value's bytes.

The four states are `(true, Reported::Something)`,
`(false, Reported::OnlyDeletions)`,
`(false, Reported::Nothing)` and `(false, Reported::Something)`,
which are the four sentences that print the command;
the fifth,
`(true, Reported::OnlyDeletions)`,
words no command at all,
so a control over it would pass without reading anything.

The values are `every_value()`,
which is the four this brief names
(a space,
a single quote,
a double quote and a line break) and every other value the crate's printed commands are tried with:
`a path with a space`,
`it's`,
`a "double" quote`,
`a $dollar $(id) sign`,
`a line\nbreak`,
`-rf`,
`half; id`,
`star * and ? glob`,
`work-\xff`,
`it's \xff` and `a space \xc3\x28 not utf8`.

### Red, before the mend

`8e9446e8bd` was pushed and its control run on the rented machine with the mend not yet written.
The call printed `Summary [   0.024s] 1 test run: 0 passed, 1 failed, 11937 skipped`,
and the failure's own words
(`keep/control-red-before-the-mend.txt`):

```console
thread 'worktree::worktree_removal_goes_around_a_foreign_volume::tests::every_way_on_a_refusal_offers_keeps_the_operand_as_one_word' panicked at src/native/worktree/worktree_removal_goes_around_a_foreign_volume_tests.rs:317:17:
the line for begun=true reported=Something and operand "a path with a space": the command "git worktree remove --force a path with a space" reads as [[103, 105, 116], [119, 111, 114, 107, 116, 114, 101, 101], [114, 101, 109, 111, 118, 101], [45, 45, 102, 111, 114, 99, 101], [97], [112, 97, 116, 104], [119, 105, 116, 104], [97], [115, 112, 97, 99, 101]], and the control expected [[103, 105, 116], [119, 111, 114, 107, 116, 114, 101, 101], [114, 101, 109, 111, 118, 101], [45, 45, 102, 111, 114, 99, 101], [97, 32, 112, 97, 116, 104, 32, 119, 105, 116, 104, 32, 97, 32, 115, 112, 97, 99, 101]]
```

so the line promised one operand and pasted as five words,
the last four of which are `a`,
`path`,
`with`,
`a` and `space`,
which Git reads as a worktree named `a`.

### Green, after the mend

`ac7dc5c1fd` carries the mend and the control over the same values read as paths.
The same filter on the same machine printed `Summary [   0.041s] 14 tests run: 14 passed, 11924 skipped`
(`keep/control-green-after-the-mend.txt`),
which is the whole module,
so the four controls the file already had read the lines the same way as before.

The control also covers the operands that are not UTF-8,
which is the case the lossy text could never pass:
the value's bytes are compared with the word the parser reads,
so `work-\xff` proves the printed `$'work-\xff'` is the path on disk.

## Step 4: the check, clippy and tests on a rented machine

The crate's check,
clippy and tests ran on one machine rented on OVHcloud,
`xn-r1`,
made by the first call and destroyed by the last one.
Every call ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax` at 6G or 12G,
`CPUQuota=200%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=2400`,
and named `MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`,
the backend and the size the owner's decision fixes.
No crate of this round compiled on this workstation.

Each line below is one call:
the tree it ran on,
its exit status,
the wall time the process tool reported for it when it ended,
and the highest memory the machine printed as its own last line.

- `native:rented:check` on `8e9446e8bd`:
  exit 0 in 380 s,
  5,727 MiB,
  `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 50s`.
- `native:rented:test` with the filter `every_way_on_a_refusal_offers_keeps_the_operand_as_one_word` on `8e9446e8bd`:
  exit 100 in 228 s,
  7,939 MiB,
  `Summary [   0.024s] 1 test run: 0 passed, 1 failed, 11937 skipped`.
  This is the red run "Step 3" quotes.
- `native:rented:test` with the filter `worktree_removal_goes_around_a_foreign_volume::` on `ac7dc5c1fd`:
  exit 0 in 145 s,
  5,586 MiB,
  `Summary [   0.041s] 14 tests run: 14 passed, 11924 skipped`.
- `native:rented:clippy` on `ac7dc5c1fd`:
  exit 0 in 167 s,
  6,062 MiB,
  `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 02s`.
- `native:rented:check` on `a6df40f639`,
  the merge:
  exit 0 in 156 s,
  6,485 MiB,
  `Finished dev profile ... in 41.27s`.
- `native:rented:clippy` on `a6df40f639`:
  exit 0 in 184 s,
  7,305 MiB,
  `Finished dev profile ... in 57.37s`.
- `native:rented:test` with the filters `worktree_removal_goes_around_a_foreign_volume::`,
  `source_guard::` and `a_printed_command_and_its_words::` on `a6df40f639`:
  exit 0 in 211 s,
  `Summary [  18.535s] 271 tests run: 271 passed, 11673 skipped`.
  That is the module,
  the whole `source_guard` module the package's guide asks a round that changes Rust to run,
  and the parser's own controls.
- `native:rented:test:binary` with the filter `worktree_removal_around_a_volume` on `a6df40f639`:
  exit 0 in 124 s,
  `Summary [   2.119s] 11 tests run: 11 passed, 1442 skipped`.
  These start the built executable against real Git,
  so they are the ones that exercise the changed caller of the report rather than the report alone,
  and one of them reads the printed `git worktree remove --force ../topic`.

Every call this round made to a rented machine,
with the memory each machine reported and the last line of its own output,
is in `keep/the-calls-to-a-rented-machine.txt`.
That record holds 19 calls,
of which the ones that failed for reasons that were not this round's code are these,
by cause rather than one row each:

- two calls of `native:rented:test:binary`,
  the first with the filter `binary_worktree_removal_around_a_volume::`
  and the second with `binary::tests::worktree_removal_around_a_volume::`,
  each ran no test:
  `Summary [   0.001s] 0 tests run: 0 passed, 1453 skipped`,
  `error: no tests to run`,
  exit 4.
  The reason is the `native_binary` target's module path:
  it starts at the target's own root,
  `binary_tests.rs`,
  so the module is `worktree_removal_around_a_volume` with no folder before it.
  The target refuses a filter that names nothing rather than answering green,
  which is the guard the package's guide asks for,
  and the third call,
  with the bare module name,
  ran 11 tests.
- one `native:rented:test` at its launcher:
  `mvm --backend ovh exec xn-r1 -- sh ...launch.sh exited 1:`
  `the launcher was refused, so 'xn-r1' started none of rented-action.log.step.sh`.
  (that log name is the record's:
  since `bc6ca95ab1` (2026-12-01T21:01:50-05:00),
  each call names its own `rented-action-<action>-<token>.log`,
  and its step file is that name with `.step.sh` after it.)
  A `mvm --backend ovh exec xn-r1 -- hostname` probe answered `mvm-xn-r1`,
  which is the name that launcher's own check compares with,
  so the guest was reachable and the refusal was the call's alone.
- seven calls the provider's own `500 Internal server error` ended,
  all of them on `GET /v1/cloud/project/<project>/instance`,
  which is the listing that decides whether a machine of the round stands:
  - three stopped at the push,
    each naming `mvm: OVHcloud ... answered 500` in the push log the driver points at
    (one `native:rented:clippy` at 29 s,
    one `native:rented:check` at 324 s,
    and two attempts of one `native:rented:test` run as a loop);
  - four stopped earlier,
    at the listing itself,
    after which the driver treated the machine as absent and tried to make it again:
    `mvm --backend ovh list exited 1`,
    and under it `the guest recipe's create step exited 1`.
    No such attempt made a second machine:
    the listing a minute later still named the one machine the round had,
    with its build folder.

Each of the 500s was retried,
after the wait the brief names,
and every retry that reached a machine was green.
Across the whole round the listing answered the 500 from 08:17:25 to 08:45:38 of that morning,
by the modification times of the calls' own log files.
Each failure is in the report because a retry that works does not erase it:
two provider 500s in an hour are the provider's,
and the launcher refusal is not explained by anything this round read.

### What could not run on the machine, and was not run

The package's guide names two library controls and twelve executable ones that a rented machine cannot run,
and this round ran neither group:

- the two library controls ask for a ZFS fixture root and a kernel that lists namespaces,
  and the round does not touch either subject;
- the eight executable ZFS controls need the guest whose datasets may change,
  and the four terminal controls need this workstation's OpenSSH.

## Step 5: `origin/main` merged, the linter, and the rendered Markdown

`origin/main` stood at `23265e2b06` (2026-12-01T07:06:03-05:00) when this round merged it,
as `a6df40f639`,
with no conflict and no file this round wrote touched by it.
The check,
the clippy and the tests above were then run again on the merged tree.

The repository's linter was run on each of the four changed files
(three Rust and one Markdown):

- the Markdown record has no finding at all,
  which took two passes:
  `--fix` repaired the 38 findings whose break belongs and no boundary finding,
  and joining the 19 breaks the linter named repaired those;
- `worktree_removal_goes_around_a_foreign_volume_reports.rs` keeps 15 findings,
  all `markdown/semantic-line-breaks-at-no-boundary` warnings in doc comments this round did not write,
  and `git diff -U0 dd54fefee7` names this round's hunks as new lines 183 to 186,
  line 194,
  new lines 198 to 207,
  and single lines 219,
  222,
  227,
  231,
  239,
  243,
  246 and 251,
  which hold none of the 15;
- `worktree_removal_goes_around_a_foreign_volume_tests.rs` keeps 9 of the same warnings,
  and this round's hunks are new lines 28 to 33,
  123,
  184,
  230,
  new lines 255 to 327,
  and 613,
  which hold none of them;
- `worktree_remove_around.rs` keeps 13 of the same warnings on doc lines it did not touch.
  The linter also reports 13 `rust/folder-uses-links` errors in files this round did not change,
  and one `rust/avoidable-closure` step that could not run at all:
  `cargo dylint` ends with `Error: environment variable not found: RUSTUP_TOOLCHAIN`,
  so that reading is incomplete and this record says so rather than calling the run clean.
  The same two findings were true of the earlier quoting round's own lint run.

### The second machine, and the merge it ran on

`origin/main` moved again while this record was being written,
to `245e8d789e` (2026-12-01T07:46:08-05:00),
and this round merged it as `500ad6f6ff`.
`git diff --stat 23265e2b06..245e8d789e` names no file of this crate's `src/native/worktree`
and no file of this round's,
so nothing this round wrote moved under it.

The check and the clippy were then run again on a second machine,
`xn-r2`,
since the first was destroyed when Step 4 ended:

- `native:rented:check` on `500ad6f6ff`:
  exit 0 in 227 s,
  5,783 MiB,
  `Finished dev profile ... in 1m 55s`;
- `native:rented:clippy` on `500ad6f6ff`:
  exit 0 in 183 s,
  5,980 MiB,
  `Finished dev profile ... in 1m 02s`;
- `native:rented:test` with the filters `worktree_removal_goes_around_a_foreign_volume::`,
  `source_guard::` and `a_printed_command_and_its_words::` on `500ad6f6ff`:
  exit 0,
  `Summary [  18.469s] 271 tests run: 271 passed, 11680 skipped`.

That last call took seven attempts,
because the provider's listing answered `500 Internal server error` from 08:17:25 to 08:45:38 of that morning,
by the modification times of the calls' own log files
(`stat -c %y` on the four `proc_*-stdout.log` and `proc_*-stderr.log`):

- three failed at the push,
  each with `mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`
  in the push log the driver names;
- three failed earlier,
  at the listing that decides whether the machine stands,
  and the driver then tried to make `xn-r2` again because that listing had failed:
  `mvm --backend ovh list exited 1`,
  and under it `the guest recipe's create step exited 1`;
- the seventh found the listing answering and ran the tests.

Every one of those six printed no summary line,
so none of them can be read as a run that started no test.
The retries waited 90 to 120 seconds each,
which is the wait the brief names for a call of the provider's that fails.

The machine was then destroyed,
and the listing a minute later answered `no VM begins this round's prefix`.

### The third merge, which no run covers

`origin/main` moved once more,
to `74171c4454` (2026-12-01T08:48:25-05:00),
and this round merged it as `3a9205edc2`.
That merge changes 23 files under this crate's `src/native`
(`git diff --name-only HEAD~1 HEAD -- package/git-policy/cli/src/`),
all of them in `worktree_clone_forced_removal/*` and two in `index/` and one in `binary/`,
and none of this round's three files.

The check for that tree could not run.
Every attempt to make a machine of the size the owner's decision fixes was refused by the provider,
in its own words at the top of `keep/the-size-the-decision-fixes-was-out-of-stock.txt`:

```console
mvm: no flavor named "c3-16-flex" is in stock in region DE1; available: <an id>, <an id>, ...
```

Six attempts were spread from 08:53:51 to 09:21:55 that morning,
each after a failed create,
and the provider answered the same line every time.
So the last green check,
clippy and tests stand on `500ad6f6ff`,
which holds every line this round wrote,
and the merge after them is not covered by a run.
This is the round's largest gap and it is named again in "What is open".

Nothing of the failed creates was left standing:
each one asked `mvm` to destroy the machine it could not make,
and the listing after the sixth answered `no VM begins this round's prefix`.

`pandoc --from=gfm --to=html5` rendered the record once,
and the render was read:
its headings are the sections above,
no table was built,
and the only backtick and asterisks left in the output stand inside rendered code.

## What this round did not verify, and why

- That a slot's name may hold a space (Step 2).
  It is a reading of `worktree_clone_removal_proof_and_plan/removal_entry.rs`,
  not a probe,
  and the probe would need a real managed clone on a ZFS pool.
- That a dataset or a snapshot name may hold a space (Step 2).
  This round has no pool.
- What the `$'...'` form does in the login shell,
  fish,
  which the second-pass read of `0.6.1-alpha.59` calls its L4 and could not run either.
  This round's control proves the words a POSIX shell reads,
  through the parser that module proved against a real `bash`.
- That the four lines reach a person at all:
  the report function was called directly in every control,
  and the one route that prints it from a real removal was exercised only through the executable target's controls,
  which print it for a refusal the test builds rather than for a real mount point.

## The choices this round made that the brief did not decide

Each is a choice with a way not taken beside it.

1. The operand is a `&Path` and not the `&str` it was.
   Way not taken:
   keep `&str` and quote its text,
   which is one line fewer and needs no caller change.
   What that costs:
   an operand holding a byte that is not UTF-8 keeps printing U+FFFD,
   so the line names a path that is not on disk,
   and the control cannot cover `HOSTILE_BYTES`.
   What this costs:
   one signature,
   one caller,
   and four test call sites.
2. Only the four places are mended,
   and the other 11 bare commands this round found are listed.
   Way not taken:
   mend the three `git worktree remove {slot}` sentences too,
   which are the same defect.
   What that costs:
   three more files and their controls,
   which is work outside the four the brief names,
   and the brief's own second step says to list what else is found.
3. The sentence still prints no `--` before the operand,
   so a leading dash stays an option.
   Way not taken:
   `-- {quoted_operand}`,
   which the probe above shows Git accepts.
   What that costs:
   every such sentence of this crate changes,
   here and at the 66 sites the earlier round quoted,
   and that is a decision about the release's printed text,
   not about this file.
4. The control reads every value the crate's printed commands are tried with rather than the four the brief names.
   Way not taken:
   the four only.
   What that costs:
   nothing but run time,
   and what it buys is the `$`,
   the `;`,
   the glob and the bytes that are not UTF-8,
   which is the boundary rule the brief quotes.

## No process, unit, container or guest is left

Both machines this round made were destroyed by its own destroy task,
and each answered with `git-policy rented machine: '<name>' is destroyed and nothing of it is left`:

- `xn-r1`,
  in 73 s,
  after Step 4;
- `xn-r2`,
  on its first attempt,
  after the calls above.

The listing run after the second destroy answered `no VM begins this round's prefix`
(`keep/machine-listing-at-the-end.txt`),
which is the line this report's own check is:
`mise exec -- mvm --backend ovh list --prefix xn-`.

`ps` over this account's processes finds no `native-rented-machine`,
`mvm`,
`podman` or `systemd-run` of this round.
`systemctl --user list-units --all "run-p*.scope"` holds 132 scopes of earlier rounds,
every one of them `failed` or `inactive` and none `running`;
the scopes this round started are gone from that list entirely,
searched by the process numbers their own starts reported.
`agent-work.slice` is active and holds no unit of this round.
This round started no container and no guest other than `xn-r1` and `xn-r2`.

## What is open

- The three other `git worktree remove` sentences the search found
  (`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:443`
  and `the_childs_act.rs:201`),
  and the two `cancel-worktree-removal` rows the merge added inside a layout-closed folder.
- The six `zfs` reads whose dataset or snapshot name is printed bare.
- A leading-dash operand,
  for these four lines and the 66 the earlier round quoted.
- No guard rechecks the class:
  the 34 sites the earlier round left bare and any new one are found only by a round that searches again.
- The merge `3a9205edc2` is not covered by a check,
  a clippy or a test run,
  because the size the owner's decision fixes was out of stock from 08:53 to 09:22 that morning.
  The tree that is covered is `500ad6f6ff`,
  which holds every line this round wrote;
  the merge changes other files of this crate and none of this round's.
  The call that closes the gap is the one Step 4 lists,
  run once a machine of that size can be rented.
- The record itself is not covered by the run that covers the code:
  the last commits change this document only.
