# The removal reports' forced command quotes its operand

Round started 2026-12-01T06:19:07-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing in this document was reviewed by anyone but this round,
and its own second pass would be the same vendor's.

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
`git log --format=%cI`)
landed beside the earlier read's F4,
and it mended 34 source files through 75 calls to
`crate::shell_quote::shell_quote(&[u8])`
(`package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
"The alpha.58 second pass: the commands a printed line tells a person to paste").
That one function decides the quoting for the whole crate:
a value whose every byte a shell leaves alone stays bare;
anything else goes in single quotes with each single quote spelled `'\''`;
a control character or a byte that is not UTF-8 is spelled in the `$'...'` form.
Its own account of the search reads:
"The search reads every release source under `src/native` (files not ending `_tests.rs`),
takes each backtick-delimited segment whose first word is a program ...,
and keeps the segments that interpolate a value".

No guard lists the places.
That is measured, not recalled:
`rg -l shell_quote src/native/source_guard` finds the name in two files,
`items_nameable_from_outside_release.txt` and
`test_waits_not_yet_bounded.txt`,
both bare lists of names,
and in no test;
`rg -l commands_a_line_prints src/native` names only
`testing/a_printed_command_and_its_words.rs`,
its own controls,
and `worktree_copying/a_worktrees_cleanliness_sentence_tests.rs`.
So the class was enumerated once by a scratch script,
the script expired with the scratch folder,
and nothing in the repository rechecks the class today.
That is why this file could stand in neither of the two groups the round reported:
the 66 it quoted,
and the 34 it listed as bare behind the layout rule
(`release-pass-findings-2026-11-27.md`, "The eight folders the layout rule closes, which is what is left").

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
(`grep -oE '`[A-Za-z_/]+\.rs`'` over its own list, sorted and counted)
and none of them is this one.
The file is not one of the eight the layout rule closes either,
so it was never in the group the round said it could not mend.
This paragraph is a reconstruction from the sources:
the script is gone,
so nothing in the record says whether it listed the site and the list was read past,
or never matched it.

What is not in doubt:
the four lines stood in the file the round read.
`git show 0acec2725e^:` with that file's path after it
prints them at lines 205, 213, 225 and 232,
the same lines the second-pass read names,
and the file was created by `d9c96d2b06` (2026-11-26T20:57:30-05:00),
four days before the quoting round.

## Step 2: the four places mended, and every other bare path or operand found

### The mend

The value is the operand the person typed,
which is a path,
so the report takes it as one rather than as text:

- `refused_beside_a_volume_report` takes `operand: &Path` instead of `operand: &str`;
- the function quotes it once, at the top,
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

Measured, not reasoned,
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
not a reproduction of the round's (609 segments, 212 interpolating, 66 quoted, 34 bare).

`find-bare-command-operands.ts` reads every `.rs` file under `src/native` that is not `*_tests.rs`,
takes each segment between two backticks on one line,
keeps those whose first word is a program from a named list of 35,
and prints those that interpolate a `{...}` value.
Its counts, before this round's mend:

- 2,620 files read;
- 72,241 backticked segments;
- 3,120 of those open with a program word;
- 234 of those interpolate a value;
- 146 of the 234 do not name the value `quoted...` or `quoted_...`, so each one is read by hand.

Seven of the 146 sit in a doc comment,
which is a pseudocode illustration and never text this crate prints.
Fifty are in the eight folders the layout rule closes
(`rust/folder-uses-links`; `release-pass-findings-2026-11-27.md`,
"The eight folders the layout rule closes, which is what is left"),
which this round leaves bare as the earlier one did:
a folder with no `uses` link cannot reach `crate::shell_quote`,
and the allow list may only lose entries.
The 89 that remain were each read at its call site,
and `classify-rows.ts` counts them from the list of places I read:
33 are already quoted,
41 interpolate a value that is no path and no operand a shell could split,
and 15 print a path or an operand bare.

Already quoted, by the quoter or by a helper that calls it
(33 segments):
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
`worktree_copying/worktree_copy_interrupted_add_settlement.rs:213`,
`:318`,
`:537`,
`worktree_copying/worktree_copy_owed_copy_notices.rs:133`,
`worktree_copying/worktree_copy_unfilled_record_notices.rs:66`,
`worktree/worktree_clone.rs:222`,
`worktree/worktree_removal_held_commits_words.rs:211`,
`worktree/worktree_slow_route_unclean.rs:56`.

A value that is no path and no operand a shell could split into two words,
each with the reason read from its own source (41 segments):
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
a host name, with every byte a host name cannot hold dropped before it is printed
(`lfs/lfs_pre_push_host_key_refusal.rs:317`);
the words after `ssh`, which are several on purpose
(`invocation/typed_network_command_relay/the_sentence_after_the_refusal.rs:156`,
`:161`).

Where one of those reasons was itself a reading rather than a lookup,
the reading is written beside it in `keep/not-a-bare-site-that-looks-like-one.txt`,
with the line of source each rests on.

Bare, and found by this round:
15 printed commands at 12 places,
four of which are this round's own and are mended.

- `worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs:205`,
  `:213`,
  `:225`,
  `:232`:
  `git worktree remove --force {operand}`.
  Mended, as "The mend" above says.
- `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:417`:
  `git worktree remove {slot}` and
  `git monochromatic-git-policy-cli cancel-worktree-removal {slot}`,
  with `slot = request.slot`,
  a `&str`
  (`worktree_clone_removal_proof_and_plan/removal_entry.rs:126`,
  "The slot the removal is about";
  `:117`,
  "the slot's name is the key of the add's binding").
  That folder already reaches the quoter,
  so the mend is one call at each format argument.
- `worktree_clone_forced_removal/the_childs_act.rs:188`:
  `git worktree remove {slot}`, the same value and the same mend.
- `worktree_removal_deferred_origin_check/origin_refusal_words.rs:167`,
  `:174`,
  `:184`:
  five `zfs` reads whose dataset or snapshot name is printed bare,
  `zfs get -H -o value defer_destroy {origin_snapshot}`,
  `zfs holds {origin_snapshot}`,
  `zfs list -H -o name,guid,createtxg {name}` and
  `zfs get -H -o origin {other}`.
- `worktree_clone_add_route/add_preflight.rs:309`:
  `zfs get mountpoint,canmount,setuid,devices {container}`.
- `worktree_clone_add_route/add_route_steps.rs:219`:
  `zfs get mountpoint {container_dataset}` and `zfs inherit mountpoint {name}`.

The three `git worktree remove` sentences are the same defect as the four this round mends,
and are what a later round should take first:
each is one quoting call at the format argument,
and the control this round wrote works for them with `request.slot` in place of the operand.
That a slot's name can hold a space is not measured here;
it follows from the slot naming the worktree's folder
and from a person being able to add a worktree at any path,
and it is a reading of the sources, not a probe.
Left unmended because the brief names four places and says to list what else is found,
and a change to those files would be mine to justify beyond this task.

The six `zfs` reads are a different subject:
a dataset or a snapshot name is a name in the pool's namespace,
and whether such a name may hold a space is settled by neither this crate's sources nor anything this round read,
so they are named as places whose quoting is unverified rather than as proven defects.
No probe of them is possible here:
they need a pool, and this round runs none.

## Step 3: the control, red first

The control is `every_way_on_a_refusal_offers_keeps_the_operand_as_one_word`
in `worktree/worktree_removal_goes_around_a_foreign_volume_tests.rs`,
added in `8e9446e8bd`, before any line of the mend.

What it does, for each value and each of the four states of the tree that word such a sentence:

- calls `refused_beside_a_volume_report` with the value as the operand;
- takes the command out of the printed line with
  `command_of(line, "git worktree remove --force")`,
  so it judges the bytes a person copies rather than a command the control composed;
- parses that text with
  `expect_words`,
  which is `the_words` of `testing/a_printed_command_and_its_words.rs`:
  a parser of the shell's own word rules,
  proved against a real `bash` by that module's own control
  (`printf '%s\0' <quoted>`, so the value is never run),
  and made to refuse an unquoted `$(`,
  a backquote,
  `;`,
  `|`,
  `&` and `$`;
- compares the words with `git`, `worktree`, `remove`, `--force`
  and the operand as one word of exactly the value's bytes.

The four states are
`(true, Reported::Something)`,
`(false, Reported::OnlyDeletions)`,
`(false, Reported::Nothing)` and
`(false, Reported::Something)`,
which are the four sentences that print the command;
the fifth,
`(true, Reported::OnlyDeletions)`,
words no command at all,
so a control over it would pass without reading anything.

The values are `every_value()`,
which is the four this brief names
(a space, a single quote, a double quote and a line break)
and every other value the crate's printed commands are tried with:
`a path with a space`,
`it's`,
`a "double" quote`,
`a $dollar $(id) sign`,
`a line\nbreak`,
`-rf`,
`half; id`,
`star * and ? glob`,
`work-\xff`,
`it's \xff` and
`a space \xc3\x28 not utf8`.

### Red, before the mend

`8e9446e8bd` was pushed and its control run on the rented machine with the mend not yet written.
The call printed
`Summary [   0.024s] 1 test run: 0 passed, 1 failed, 11937 skipped`,
and the failure's own words
(`keep/control-red-before-the-mend.txt`):

```console
thread 'worktree::worktree_removal_goes_around_a_foreign_volume::tests::every_way_on_a_refusal_offers_keeps_the_operand_as_one_word' panicked at src/native/worktree/worktree_removal_goes_around_a_foreign_volume_tests.rs:317:17:
the line for begun=true reported=Something and operand "a path with a space": the command "git worktree remove --force a path with a space" reads as [[103, 105, 116], [119, 111, 114, 107, 116, 114, 101, 101], [114, 101, 109, 111, 118, 101], [45, 45, 102, 111, 114, 99, 101], [97], [112, 97, 116, 104], [119, 105, 116, 104], [97], [115, 112, 97, 99, 101]], and the control expected [[103, 105, 116], [119, 111, 114, 107, 116, 114, 101, 101], [114, 101, 109, 111, 118, 101], [45, 45, 102, 111, 114, 99, 101], [97, 32, 112, 97, 116, 104, 32, 119, 105, 116, 104, 32, 97, 32, 115, 112, 97, 99, 101]]
```

so the line promised one operand and pasted as five words,
the last four of which are `a`, `path`, `with`, `a` and `space`,
which Git reads as a worktree named `a`.

### Green, after the mend

`ac7dc5c1fd` carries the mend and the control over the same values read as paths.
The same filter on the same machine printed
`Summary [   0.041s] 14 tests run: 14 passed, 11924 skipped`
(`keep/control-green-after-the-mend.txt`),
which is the whole module,
so the four controls the file already had read the lines the same way as before.

The control also covers the operands that are not UTF-8,
which is the case the lossy text could never pass:
the value's bytes are compared with the word the parser reads,
so `work-\xff` proves the printed `$'work-\xff'` is the path on disk.

## Step 4: the check, clippy and tests on a rented machine

Not yet written.

## Step 5: `origin/main` merged, the linter, and the rendered Markdown

Not yet written.

## What is open

- The three other `git worktree remove` sentences the search found
  (`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:417`,
  `the_childs_act.rs:188`).
- The six `zfs` reads whose dataset or snapshot name is printed bare.
- A leading-dash operand, for these four lines and the 66 the earlier round quoted.
- No guard rechecks the class:
  the 34 sites the earlier round left bare and any new one are found only by a round that searches again.
