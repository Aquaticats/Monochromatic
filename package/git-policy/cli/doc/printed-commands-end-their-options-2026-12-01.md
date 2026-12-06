# A printed command ends its options before the operand a person named

Round started 2026-12-01T09:43:21-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing here was reviewed by anyone but this round,
and its own second pass would be the same vendor's.

The issue is 6832,
`git-policy-cli: a printed command's operand that begins with a dash is read as an option,
eleven printed commands still name an operand bare,
and no guard holds the class`.

Every step is filled in as it is done,
so a run that ends early leaves this record true.

## The subject, and what the two merges before this one left

The wrapper prints commands for a person to paste.
Merge `f8b4133855` quoted the operand at 66 of them through the crate's one `shell_quote`,
and merge `bf4c11e678` did the same for the four `git worktree remove --force` sentences of a foreign volume's report.
Quoting settles which words reach the program.
It does not settle what the program does with a word that begins with a dash,
and no guard rechecked the class,
so the shape came back in four sentences and could have come back in any new one.

The rule the mend rests on is the repository's:
"Text crossing syntax boundaries obeys destination grammar:
 encode at final interpolation" (`AGENTS.md` rule `SYB`),
and the end-of-options mark is what a program's own grammar needs before a word that may begin with a dash.

## Step 1: every printed command whose operand a person could have named

### The search, and how its counts moved

The search is the one the round merged as `bf4c11e678` kept,
`find-bare-command-operands.ts`:
every backtick-delimited segment of one line of a release source under `src/native`
whose first word is one of 35 programs,
listed with the values it interpolates.

On the tree this branch started from (`972ee2d731`,
`main`),
it printed 2,626 files,
72,432 backticked segments,
3,123 that open with a program word,
and 237 that interpolate a value.
After this round's mend,
on `cd3a33907c`,
it prints 2,626 files,
72,483 segments,
3,126 that open with a program word,
and 237 that interpolate a value:
the same 237 places,
which is what a change to how a value is built and not to which values a sentence prints looks like.

The programs those 237 places start,
with how many places each starts (`awk -F'\t'` over the search's rows,
`print $3`,
then the first word):

- `git`:
  161
- `zfs`:
  21
- `rm`:
  16
- `btrfs`:
  7
- `chmod`:
  6
- `systemctl`:
  5
- `ssh`:
  4
- `mv`:
  4
- `umount`:
  3
- `ls`:
  3
- `chown`:
  3
- `mount`:
  2
- `sudo`:
  1
- `journalctl`:
  1

### What each of those programs does with a word that begins with a dash

Measured with the real program in a throwaway folder under this run's scratch folder wherever a run is safe,
and read from the program's own source where it is not (ZFS and Btrfs,
whose probes need a device or a pool this workstation may not open,
`systemctl`,
whose request a run may not make,
and `sudo`,
which no command of this round runs).
The whole capture is in the run's `keep/measured-what-each-program-does-with-a-dash-word.txt`;
what it settles,
program by program:

- **git** honours the mark,
  and the four sentences this round's subject names are measured:
  `git worktree remove --force -rf` answers `error: unknown switch 'r'`,
  and `git worktree remove --force -- -rf` answers `fatal: '-rf' is not a working tree`,
  which is the word read as the worktree.
  The same holds for `git worktree unlock -- <worktree>`,
  `git worktree repair -- <path>`,
  `git worktree prune --`,
  `git update-ref -d -- <ref>` and `git push -- <remote> <refspec>`.
  Two shapes need no mark,
  and one must not have it:
  `git -C <folder>` reads the next word as the folder whatever it begins with
  (`git -C -rf-folder status` answered about that folder,
  and `git -C -- -rf-folder status` answered `cannot change to '--'`),
  `git commit -F <file>` does the same,
  and `git log <commit>` needs none because a commit id is hexadecimal.
- **rm**,
  **rmdir**,
  **chmod**,
  **chown**,
  **mv**,
  **ls**,
  **mount** and **umount** honour the mark,
  each measured:
  without it the word is an option (`rm: invalid option -- '-'`,
  `chmod: invalid mode: '-rf-mode'`),
  and with it the word is the path (`chown: changing ownership of '-rf-chown': Operation not permitted`,
  `umount: <path>: not mounted.`,
  `mount: <path>: must be superuser to use mount.`).
- **ssh** honours the mark:
  `ssh -rf-host true` answers `unknown option -- r`,
  and `ssh -- -rf-host true` answers `hostname contains invalid characters`,
  which is the host read as a host.
- **journalctl** does not reach the mark at all:
  its `-u` consumes the next word
  (`journalctl -u -rf-unit` answered `-- No entries --`),
  and `journalctl -u -- -rf-unit` answered `unrecognized option '--'`,
  so no mark is written before a unit name.
- **zfs** reads its words with POSIX `getopt` and `getopt_long`
  (`cmd/zfs/zfs_main.c` at 2223,
  3892 and 4101 among others),
  which consumes `--` and ends option reading at it,
  so the mark would be honoured.
  It is not written there anyway,
  because a dataset,
  snapshot or bookmark name cannot begin with a dash in the commands this crate prints:
  OpenZFS's own name checker (`module/zcommon/zfs_namecheck.c`,
  `valid_char` at 49 to 55 and `entity_namecheck` at
  173) accepts a `-` and a space anywhere in a component,
  but every name this crate prints is a whole dataset name,
  whose first component is the name its pool was made with,
  and a pool's name is one a person chose at `zpool create`...
  **this is wrong as written and the round has to settle it before it ends**:
  see "What is open".
- **systemctl** (read,
  version 262):
  a unit name may begin with a dash,
  and systemd's own tools read their words with `getopt_long`,
  which honours the mark.
  Every `systemctl` sentence of this crate prints a unit name out of the crate's own constants or a slot number,
  so no mark is written there.
- **btrfs** is read the same way:
  `cmds/subvolume.c` reads its words with `getopt_long`,
  so `btrfs subvolume delete -- <path>` names the path.

### The places left, each with its reason

The guard's own list is the whole of this,
and its entries are of three kinds:

- one class per reason a place needs no mark:
  a unit name,
  a reference name or a commit id,
  the words of a command,
  the value of an option that consumes its next word,
  and a name another program's grammar decides;
- `issue-6818-s-folder`:
  the sentences of `src/native/worktree_clone_forced_removal/`,
  which issue 6818 and seven running rounds own;
- `a-folder-the-layout-rule-closes`:
  the eight folders with no `uses` link to this crate's quoter.

## Step 2: the builder, and the places that use it

`worktree/shell_quote.rs` gains two functions beside the quoter:

- `operand_after_the_end_of_options(value: &[u8]) -> String` writes the mark a program honours and then the value
  quoted for a shell:
  `-- '<value>'`.
- `operand_under_a_dot_slash(value: &[u8]) -> String` writes a relative path whose first bytes are a folder:
  `'./-rf'`.
  It is the form for a program whose own option reader refuses the mark.

Both are one sentence each,
and a sentence that prints an operand takes its whole operand part from one of them,
so a new sentence cannot print the mark without the quoting or the quoting without the mark.

## Step 3: the control over the builder

`worktree/shell_quote_tests.rs` gains three controls:

- `the_end_of_options_mark_and_the_value_are_the_two_words_a_program_reads`,
  which asks a real `bash` for `printf '%s\0' <built>` and compares the words with `--` and the value,
  for a plain value,
  `-rf`,
  a value with a space and a value that is not UTF-8;
- `a_dot_slash_puts_a_folder_in_front_of_every_value`;
- `real_git_reads_the_operand_the_mark_names_rather_than_the_option_it_looks_like`,
  which makes a worktree folder called `-rf` in a fixture,
  shows that the bare sentence is read by Git as an option
  (`unknown switch`),
  and then that the built sentence removes the folder.

The last one is red against the code before the builder by construction:
its first half is the sentence as the crate printed it before this round.

## Step 4: the places mended, and the places left

### The places that take the operand part from a builder

Each of these sentences now prints `-- ` and the quoted value through `operand_after_the_end_of_options`,
or a folder and the quoted value through `operand_under_a_dot_slash`:

- `git worktree remove --force <operand>`:
  the submodule report and the registration's unfinished report
  (`worktree/worktree_remove_reports.rs`),
  the four sentences of a refusal beside a foreign volume
  (`worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs`,
  whose control expected the operand bare until this round),
  the forced removal of `worktree_copying/a_bound_slots_removal_sentences.rs`,
  `a_worktrees_cleanliness_sentence.rs`,
  and the two notices of an interrupted add's settlement
  (`worktree_copying/worktree_copy_interrupted_add_settlement.rs`,
  `worktree_copy_owed_copy_notices.rs`,
  `worktree_copy_unfilled_record_notices.rs`);
- `git worktree remove <operand>`:
  `worktree/worktree_removal_held_commits_words.rs`,
  `worktree/worktree_landed_sweep_notice.rs` (a command this round found by reading the sentences that print another
  sentence's command,
  which the search cannot see),
  `worktree_copying/worktree_copy_source_still_being_filled.rs`;
- `git worktree unlock <slot>` and `git worktree repair <path>`:
  `worktree_clone_add_route/add_registration_lock.rs`,
  `worktree_clone_link_repair/repair_report.rs`;
- `git push <remote> ...`:
  the two notes of `push/auto_push_destination_by_push_default.rs`,
  the two of `push/auto_push_destination_by_refspecs.rs`,
  and the three of `push/push_failure_notice_words.rs`;
- `rm --recursive <path>`,
  `chmod --recursive u+rwx <path>`:
  the removal reports' registration commands;
- `umount <path>` and `btrfs subvolume delete <path>`:
  the registration's volume report and the walk's boundary refusal
  (`subvolume/subvolume_remove_walk_boundary_and_refusal.rs`),
  and the four of `worktree/worktree_removal_leavings_a_command_queues_again.rs`;
- `git merge <reference>`,
  `git merge --ff-only <remote>/<branch>`,
  `git update-ref -d <reference>`:
  `merge/merge_isolation_apply_findings.rs`,
  `merge/merge_isolation_apply_record.rs`,
  `push/auto_push_reconcile_run.rs`;
- `git worktree remove --force <slot>` and `cancel-worktree-removal <slot>`:
  `worktree_clone_add_route/add_plan_stop.rs`,
  `worktree_copying/a_bound_slots_removal_sentences.rs`.

### The places that stay as they are, each with its reason

The guard's list is the whole of it:
68 entries over 166 placeholders,
in eight classes.
Six classes say why a place needs no mark,
and the round writes each of those readings here rather than on the list:

- **a unit name** (5 entries):
  `systemctl --user stop <unit>` prints a name this crate composes from its own constants
  or a slot number,
  never a word a person typed.
- **a reference name or a commit id** (11 entries):
  `git log`,
  `git show`,
  `git merge`,
  `git update-ref -d`,
  `git reset`,
  `git diff` print either a hexadecimal object id,
  which cannot begin with a dash,
  or a full reference name beginning `refs/`.
  That a reference **may** begin with a dash is measured
  (`git update-ref refs/heads/-rf <oid>` exits 0),
  which is why the sentences that print a reference a person typed take the mark.
- **the words of a command** (9 entries):
  `git {word}`,
  `git {}` and `git reset <hatch> --hard` print the skeleton of a command rather than one operand.
- **an option or its value** (4 entries):
  `git -C <folder>` and `git commit -F <file>` read the next word as their value whatever it begins with (measured),
  so neither a mark nor a shield belongs there,
  and the twelve `git -C` commands of `a_worktrees_cleanliness_sentence.rs` are the same case.
- **a name in another grammar** (6 entries):
  a Git configuration variable,
  an OpenZFS property,
  a user name in `chown`,
  a host name after `ssh`,
  the placeholder a sentence asks the person to fill,
  and Git's own syntax
  (`@{upstream}`,
  `^{commit}`) inside a sentence that teaches it.
- **the program refuses the mark** (2 entries):
  the wrapper's own `convert-worktree-to-subvolume` answers a `--` word with `unknown option --`,
  and `settle-worktree-clone-record` with "a `--` separator has nothing after it in this command" (both measured).
  The conversion's path is absolute as well,
  and a slot that begins with one dash already reaches the settling command as its slot,
  so no printed form widens what those two grammars accept.
- **issue 6818's folder** (3 entries):
  `worktree_clone_forced_removal/`,
  which this round changes no line of.
- **a folder the layout rule closes** (28 entries):
  the eight folders the round of 2026-11-27 recorded,
  and a ninth this round found,
  `worktree_removal_deferred_origin_check`,
  whose five ZFS reads it mended first and then put back:
  `rust/folder-uses-links` answered that the folder uses `crate::shell_quote::operand_after_the_end_of_options` and
  has no `uses` link to `src/native/worktree`,
  and that a tolerated loop may only lose uses.

The quoted places this round did mend are the six ZFS reads of the add route
(`worktree_clone_add_route/add_preflight.rs` and `add_route_steps.rs`),
which take the operand part and the mark.

## Step 5: the guard, and its red run

`source_guard/every_printed_command_ends_its_options_first_tests.rs` is the guard.
What it reads,
and what it accepts,
is in its own top doc.
The red run,
with the file its output is kept in,
is recorded below once the machine that runs it is rented.

The plant was one word in `worktree_kept_notices.rs`:
the sentence that names `git worktree remove` took its operand from `shell_quote` again,
which is the shape the crate printed before this round.
The guard's own control,
run on the rented machine with the plant in place,
answered:

```console
    thread 'source_guard::every_printed_command_ends_its_options_first_tests::every_printed_command_ends_its_options_before_the_operand_a_person_named' panicked at src/native/source_guard/every_printed_command_ends_its_options_first_tests.rs:938:5:
    merge/merge_isolation_apply_record.rs: prints 1 placeholder(s) with no mark and no builder and is not on the list
    worktree/worktree_kept_notices.rs: prints 1 placeholder(s) with no mark and no builder and is not on the list
    worktree_clone_add_route/add_plan_stop.rs: the list gives 2 placeholder(s) and the file prints none
     Summary [   1.316s] 1 test run: 0 passed, 1 failed, 11967 skipped
```

so the guard named the plant,
and two more places:
one this round had left in a state that morning (a reference sentence the guard reads as bare,
now on the ledger's reason),
and one whose list entry had gone stale because a builder had begun answering for it.
Both were mended,
and the plant was taken out in the same call,
so the worktree holds no bare sentence of this round's.
The whole output is in the run's `keep/the-guard-red-with-one-planted-bare-operand.txt`.

With the plant out,
the same filter answered `Summary [   1.281s] 158 tests run: 157 passed, 1 failed, 11810
skipped` over the guard's four controls,
the four new ones in `worktree_copying/one_mended_command_of_each_program_tests.rs`,
and the forty of `worktree::shell_quote`.
The one failure was a control of `worktree_copy_stage_claim` that still spelled a word the report now prints with the
mark in front of it;
it and four of `worktree_copy_source_still_being_filled` were then mended,
and the run after them is the one Step 6 records.

## Step 6: the control over a mended sentence of each program

`worktree_copying/one_mended_command_of_each_program_tests.rs` drives one mended sentence of each program this round
mended,
with `every_value()` of `testing/a_printed_command_and_its_words.rs` and with `-rf`,
`--force` and `-`:

- `git worktree remove --force <slot>`,
  through `an_unmounted_clones_sentence`;
- the same command through `a_worktrees_cleanliness_sentence`,
  whose `git -C '<slot>' status` is read as the value of the option it follows;
- `umount <path>` and `btrfs subvolume delete <path>`,
  through `registration_volume_report`;
- `rm --recursive <folder>` and `chmod --recursive u+rwx <folder>`,
  through the two submodule reports.

Each command is taken out of the printed line with `command_of` and parsed with `expect_words`,
which is the parser the merged round's control uses,
so the control judges the bytes a person copies.
The programs this control does not drive,
and why:

- `git push`:
  its sentences are made by private functions of `push/`,
  and the notes they build are covered by `push/auto_push_tests.rs` and `push/push_failure_notice_tests.rs`,
  which this round updated to expect the mark;
- the six ZFS reads:
  their sentence is reached only through an `OriginRefusal`,
  which this round could not build without a pool,
  and no rented machine has one;
- `git worktree unlock` and `git worktree repair`:
  their sentences are built inside `StepRefusal` and `LinkRepair` values whose constructors need a managed clone.

## Step 7: the check, the clippy and the tests on a rented machine

The size the owner's decision fixes,
`c3-16-flex`,
was out of stock at 15:49Z and again at 15:57Z,
and the provider's listing answered `500 Internal server error` on two more attempts;
the fifth made the machine,
which is `wd-r1` under this round's prefix.
Every call ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax` at 6G or 8G,
`CPUQuota=200%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec`.

- `native:rented:check` on `9e477b5d35` with the machine prepared:
  exit 0,
  151 s,
  5,754 MiB,
  `Finished dev profile [unoptimized + partial debuginfo] target(s) in 49.19s`.
- `native:rented:test` with the filter `every_printed_command_ends_its_options_first_tests::every_printed_command_ends_its_options_before_the_operand_a_person_named`,
  the plant in place:
  exit 100,
  208 s,
  7,978 MiB,
  the red run Step 5 quotes.
- `native:rented:test` over the guard's four controls,
  the four new controls and `worktree::shell_quote`:
  exit 1,
  158 tests,
  157 passed,
  1 failed (a control that spelled a word this round moved).
- `native:rented:test` over `worktree_copying::` and the modules this round changed:
  exit 1,
  730 tests,
  725 passed,
  5 failed,
  all five of them expectations of a word this round moved,
  mended afterwards.
- `native:rented:test` over the whole mended set on the merged tree (`c34…`):
  exit 1,
  3,297 tests,
  3,296 passed,
  1 failed,
  8,729 skipped.
  The one failure is `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`,
  which the package's own guide says a rented machine cannot run
  (`doc/how-to-write-this-packages-code-and-tests.md`,
  "What cannot run there"),
  because it asks for a ZFS fixture root;
  this round did not run it on the workstation either,
  because that compiles this crate there,
  which the owner's decision of 2026-11-29 forbids.
- `native:rented:clippy` on the merged tree:
  exit 0,
  155 s,
  7,351 MiB,
  `Finished dev profile [unoptimized + partial debuginfo] target(s) in 56.27s`.
- `native:rented:test:binary` with the filters `worktree_removal_around_a_volume` and `reconcile_report_shown_once`:
  exit 0,
  13 tests run,
  13 passed,
  1,443 skipped.

## Step 8: the linter, the rendered record, and the two merges of `main`

`origin/main` stood at `34b8f2cb9f` (the merge of issue 6815's branch) when this round merged it.
`git diff --name-only HEAD~1 HEAD -- package/git-policy/cli/src/native` names 53 files,
of which one is a place this round changed:
`worktree/worktree_remove_reports.rs`,
where `main` restructured `a_folder_that_came_back_report` (a `WhyItStayed` enum,
`NAMED_NAMES`,
and `kept` where `met` stood) inside the very function whose operand part this round builds.
The merge's word-level reader combined them,
and the check,
the tests and the clippy were run again on the merged tree.

The repository's linter,
run from the worktree's root over the two files this round's last commits touched and over
the 44 files its first commits touched,
reports 13 findings,
every one of them `rust/folder-uses-links` in a file this round did not change (`invocation/`,
`worktree_clone_cancel_and_settle_commands/`,
and `worktree_clone_forced_removal/the_detached_child.rs`),
and one `rust/avoidable-closure` step that cannot run
(`cargo dylint` ends with `Error: environment variable not found: RUSTUP_TOOLCHAIN`).
No finding of a rule about code stands on a line this round wrote.
This record's own Markdown keeps a second class,
measured on the resumed tree:
`monochromatic-lint package/git-policy/cli/doc/printed-commands-end-their-options-2026-12-01.md` answers 53
`markdown/semantic-line-breaks` errors and 1 `markdown/semantic-line-breaks-at-no-boundary` warning,
and no other code.
Their fix is to join the two lines a finding names,
and a join that makes a line wider than the crate's own style allows is named again by the same rule,
so two rounds of joining have moved these breaks around rather than emptied the class;
the record names the state here rather than posing the file as clean,
and a later round that wants the file clean has to rewrite its paragraphs rather than join them.
Its `--fix` pass rewrote the line breaks of the two new files,
which is where the 99 changed lines of the guard's own file came from.

`pandoc --from=gfm --to=html5` rendered this record once,
and the render was read.

## No process, unit, container or guest of this round is left

The one machine this round made,
`wd-r1`,
was destroyed by its own destroy task,
which answered `git-policy rented machine: 'wd-r1' is destroyed and nothing of it is left` in 41 s.
The listing run afterwards answered `no VM begins this round's prefix`
(`mise exec -- mvm --backend ovh list --prefix wd-`,
its output in the run's
`keep/machine-listing-at-the-end.txt`).
`ps` over this account's processes finds no `native-rented-machine`,
`mvm`,
`podman` or `systemd-run` of this round:
the `systemd-run` processes it lists are the other rounds' Pi drivers,
each waiting on a unit named for its own issue.
`systemctl --user --no-ask-password list-units --all 'run-p*.scope'` names eight scopes still running,
and their process
numbers are all later than the last scope this round started
(`run-p4067056-i37628265.scope`,
the listing above),
so none is this round's:
every scope it started ended with its own call,
and the process tool reported each one's exit.
This round started no container and no guest other than `wd-r1`.

## The resume of 2026-12-01, after the round on issue 6818 merged

Resumed by the session that started this round,
because one merge landed after it ended:
the round on issue 6818 merged as `65f68006a3` at 13:49:56 on 2026-12-01,
and it made four places of `src/native/worktree_clone_forced_removal/` print a slot through the crate's shell quote
after a `--`.
The note the resume carries asks two things of this branch,
and no release line of that folder is this round's to
change.

### Point 1: the guard's list, before and after

Before the resume,
under the class of issue 6818's folder,
the list held three entries:
`the_acts_shapes_and_endings.rs` with 2 placeholders,
`the_childs_act.rs` with 1,
and `the_refusal_sentences.rs` with 2.
The merge of `65f68006a3` mended the first two and one sentence the note did not name:
`worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_sentence.rs`,
whose 4 placeholders stood under the class
of a folder the layout rule closes,
now prints its slot after a `--` as well.
The reading was measured twice,
and both agree:
a port of the guard's own reading over the merged tree,
and the guard's
own run on the rented machine,
whose finding names both numbers:

```console
    worktree_clone_forced_removal/the_acts_shapes_and_endings.rs: the list gives 2 placeholder(s) and the file prints none
    worktree_clone_forced_removal/the_childs_act.rs: the list gives 1 placeholder(s) and the file prints none
    worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_sentence.rs: the list gives 4 placeholder(s) and the file prints none
```

After the resume the list holds 65 entries over 159 placeholders,
and the three entries are gone:
`the_acts_shapes_and_endings.rs` and `the_childs_act.rs` print no unmarked placeholder,
and `the_refusal_sentences.rs`
keeps its 2 — `systemctl --user stop {}` and `cancel-worktree-removal {slot}` — so the class for issue 6818's folder
stays,
with one entry in it.
No release line of that folder changed:
`git diff --stat` over
`package/git-policy/cli/src/native/worktree_clone_forced_removal/` names only `the_childs_act_tests.rs`.
The whole `source_guard` module was run on the merged tree:
`Summary [  19.598s] 294 tests run: 292 passed, 2 failed, 11788 skipped`.
The two failures are not this list's:

- `nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other`
  named the two builders this round added (`worktree::shell_quote fn operand_after_the_end_of_options` and
  `fn operand_under_a_dot_slash`),
  which the earlier round never ran that control against;
  the two names are now on
  `source_guard/items_nameable_from_outside_release.txt` beside `worktree::shell_quote fn shell_quote`,
  and the control passes;
- `every_test_wait_is_bounded_tests::every_test_wait_is_bounded` fails on `main` as well:
  its ledger names a `.wait(`
  in `worktree_process_mount_namespace_tests.rs` for `a_real_process_in_another_mount_namespace_is_outside`,
  and the
  file holds that wait in `a_real_process_in_a_copied_mount_namespace_is_not_outside`;
  the file and the ledger are
  neither this round's nor its resume's,
  and this resume changed neither.

### Point 2: the control of the child's act, red and then green

On the merged tree,
before any edit of its expectation,
the control was run on the rented machine with the guard's own:

```console
     FAIL [   0.010s] (2/7) monochromatic-git-policy-cli worktree_clone_forced_removal::the_childs_act::tests::the_line_says_what_this_command_already_did_and_where_the_act_goes_on
     Summary [   1.322s] 7 tests run: 5 passed, 2 failed, 12075 skipped
```

Its whole output is the run's `keep/the-childs-act-control-red-on-the-merged-tree-and-the-stale-guard-list.txt`.
The release line it judges prints,
from `the_childs_act.rs`,
``and `git worktree remove -- {quoted_slot}` adopts the plan and finishes the removal``,
and the test's slot is `fix-flaky-test`,
which the quoter leaves bare,
so the line prints
`` `git worktree remove -- fix-flaky-test` adopts the plan ``.
The one expectation was corrected to that text,
the release line was not touched,
and the same control then passed
(`the-green-run-of-the-note-s-controls-and-the-published-names-attempt-1.log`).

The folder's other controls that assert a printed command are not stale:
`the_failed_acts_receipt_sentence_tests.rs` was mended by the 6818 round itself and already expects
``git worktree remove -- {THE_SLOT}`` and ``cancel-worktree-removal -- {THE_SLOT}``,
and `the_failed_acts_receipt_line_tests.rs` asserts no command at all.
Both modules were run green with the rest:
`Summary [   2.035s] 38 tests run: 38 passed, 12044 skipped`.

### What the resume did not do, and one defect it met

The crate's library test target did not compile on the merged tree,
and the defect is on `main`:
the control
`worktree_clone_removal_proof_and_plan/removal_command_path_tests.rs` built `TheHoldersAForceAsksAbout` with
`blind: &[]`,
a field another round took away (`error[E0560]: struct TheHoldersAForceAsksAbout<'_> has no field named
blind`).
No round of this crate can run a test until that line goes,
so this resume removed it,
in its own commit and
with nothing else in the file changed;
the round that owns either file mends it on `main`.
The failed build's whole output is `keep/the-crate-s-tests-do-not-compile-on-main-2026-12-01.txt`.

The resume did not verify:
that a `c3-16-flex` machine was in stock (four attempts met the provider's 500 or the
listing's refusal before one was made),
the whole library,
the executable's target,
or the one control a rented machine
cannot run (`subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`).
On the final tree,
after the second merge of `main` (`d3c45f6fd7`,
from `b9bc7d1a69`),
the whole `source_guard` module
and the note's five control modules answered
`Summary [  19.438s] 294 tests run: 293 passed, 1 failed, 11789 skipped`,
the one failure being the stale ledger line above;
the guard's list and the merged tree agree exactly at that tree
(159 placeholders over 61 entries,
no disagreement).
`native:rented:clippy` on that tree exits 0,
its own line
`Finished dev profile [unoptimized + partial debuginfo] target(s) in 26.40s`.
The one machine this resume made,
`wd-r2`,
was destroyed by its own destroy task,
which answered `git-policy rented machine: 'wd-r2' is destroyed and nothing of it is left`,
and the listing afterwards
answered `no VM begins this round's prefix` (`keep/machine-listing-at-the-end-of-the-resume.txt`).
