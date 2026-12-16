# The four Lows of the `0.6.1-alpha.60` read that a sentence or a name made untrue, and what this round did about them

Unapproved and non-final:
the owner declares completion.
This is a round's own account of what it changed,
checked and left open,
not a statement that the work is done.

The run was ended by a provider's server error at 10:41 on 2026-11-30 (-05:00) and resumed later that day;
nothing of its task changed in between,
and the worktree held no uncommitted change when it stopped.

- Branch:
  `fix/git-policy-cli-low-findings-of-the-commit-read-of-0.6.1-alpha.60-spec-sentences-say-what-the-code-does-and-a-printed-program-path-is-quoted`.
- The work this rests on:
  `main` at `0cbbc41348` (`git log --format=%cI` of it:
  `2026-12-02T11:00:55-05:00`),
  merged into the branch before its first edit;
  the branch was then merged again with `origin/main` at `9d6aeef2e9` (`a1700ead69`,
  the merge commit),
  and `origin/main` did not move again before the last check (`git rev-list --count HEAD..origin/main` answered `0`).
- What the findings were:
  findings L2,
  L4 and L6 of `doc/second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-commits-pushes-merges-and-the-rest.md`,
  and the one sentence the merge of `6c89154697` named in its own NAMED paragraph.
  That read is a second pass by a reader of the coordinating session's own vendor,
  not an independent review,
  and it ran nothing;
  every line below was therefore confirmed again on `main` before any edit.

## What stood on `main`, and whether the read was right

Line numbers are `main`'s at `0cbbc41348`;
the read's are the tag's,
and they agree wherever the file did not move between the tag and that commit.

### L2, the carried record: right, and true

`SPEC.md:21753` said "A carried record is the record the proof would have written for the same file,".
The proof,
`src/native/index/index_reset_worktree_stat_landing.rs`'s `record`,
answers `None` where the attributes may convert the bytes (`:385`),
where `conversion_is_the_identity` fails (`:387`),
where the file does not fit what is left of `CONTENT_LIMIT` (`:391`),
and where the bytes hold a carriage return or the blob differs (`:395`).
`src/native/index/index_reset_worktree_stat_carried.rs`'s `carried_stat` asks none of that and hands
back the staging index's own stat data (`:164`),
so a carriage-returned file,
a file under a clean filter and a file past the cap carry a record the proof would have refused.
That is what the plan page says the carry buys beyond the proof
(`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md:1777`),
so the code is right
and the sentence was not.

### L4, the printed `--version` command: right, and true

`src/native/landing/service_messages_of_no_service_and_no_manager.rs:83` printed "`{program} --version`",
and `program` was `program.display().to_string()`
(`src/native/landing/service_commit_input_notes_and_embedded_commit.rs:462`),
so a path with a space,
a quote or a `$` reached the program as other words or as a substitution.
`SPEC.md:17824` says every path is quoted for a shell,
and `src/native/source_guard/every_printed_command_ends_its_options_first_tests.rs:33` read only a segment
"whose first word is one of `PROGRAMS`",
so the shape that command has was read by nothing.

### L6, the document-name guard and the names: right, and true, and one sentence beside it wrong

`src/native/source_guard/a_name_a_document_names_is_one_a_release_file_defines_tests.rs:276` was named
`every_word_a_document_points_a_reader_at_is_one_a_release_file_defines` and looped over four entries.

Seven names were confirmed,
by search over `src`,
`bin` and `mise.toml`,
to be defined by no release file:
`SPEC.md:8303` `run_coordinated_action`,
`SPEC.md:15368` `two_releases_write_one_unit_text_naming_the_link`,
`SPEC.md:15369` `a_release_change_moves_the_link_and_asks_the_manager_nothing`,
`SPEC.md:15370` `an_installation_whose_link_names_another_program_is_not_in_place`,
`SPEC.md:15371` `a_link_naming_a_removed_program_is_pointed_at_this_program`,
`SPEC.md:15848` `integrate_and_push_awaiting`,
and `README.md:1111` `zfs_bclone_wait_dirty`.

One more claim in the same paragraph was false,
which the read did not name:
`SPEC.md:15347` to `:15350` said "`in_place` counts an installation only while the link names the executable the commit
runs".
`in_place_with` (`src/native/service/service_provision_what_is_already_in_place.rs:64` to `:120`) reads the unit texts,
the record of what the manager was told,
the earlier releases' units and the socket,
and no link;
`provision` points the link before it asks
(`src/native/service/service_provision.rs:427` and `:429`).
That is why the fourth name had no control
that could bear it:
nothing in this crate asks that question.

The measurement the module doc now carries:
of the backticked names of three or more words in `README.md` and `SPEC.md`,
28 appear in no release file on `main`.
The read counted 20 at the tag and named 7 of them as this program's;
the difference is names of controls that moved or were dissolved between the tag and `main`.

### The sentence the merge named: right, and the SPEC sentence false

`SPEC.md:24761` said the preparation refuses "with the same sentence a person reads for a capture that is gone".
The two printed sentences are:

- `src/native/landing/service_prepare.rs:199`:
  "The change this commit was prepared from cannot be read:
  the private index of this attempt,
  {},
  is not there,
  so this commit was not made.
  Run the commit again.
  Your staged changes and your working files are as they were."
- `src/native/landing/service_replay_the_captured_change.rs:308`:
  "The change this commit captured cannot be read back:
  the private index of the attempt that captured it,
  {},
  is not there,
  so this commit was not made.
  Run the commit again.
  Nothing in the repository changed."

They differ in their first clause and in their closing sentence,
so "of the same shape" is true and "the same sentence" was not.

## What each place says now

### `SPEC.md`, the carried record

Before:

```text
A carried record is the record the proof would have written for the same file,
so nothing a person sees changes:
```

After:

```text
A carried record is the stat data Git's own add took from the file when the commit was staged,
which is not always the record the proof would have written:
the proof declines a file whose bytes hold a carriage return,
whose attributes may convert them,
or that does not fit what is left of `CONTENT_LIMIT`,
and the staging index holds stat data for those too.
Nothing a person sees changes:
```

### `SPEC.md`, the two refusals of a commit whose private index is gone

Before:

```text
with the same sentence a person reads for a capture that is gone.
```

After:
a sentence of the same shape as the one a person reads for a capture that is gone,
and not the same sentence,
with both sentences quoted in full and the closing sentence each one gives named.
The quoted text was checked against the format strings and the constants it comes from before the commit,
and it renders as written.

### `SPEC.md`, the names of the install paragraphs

Before,
the four control names and the `in_place` sentence quoted under "What stood on `main`".
After:

- "every provisioning points the link,
  and the link the releases before this one named,
  before anything starts";
- "`in_place` reads none of either link,
  so `provision` points the link before it asks,
  and what `in_place` answers about is the unit texts,
  the record of the texts the manager was told,
  the earlier releases' units left behind,
  and the socket";
- the test list:
  `a_release_change_of_every_kind_changes_no_unit_text`,
  `a_moved_program_moves_only_the_link`,
  `units_are_in_place_only_when_they_match_and_the_socket_exists`,
  `a_machine_carrying_either_earlier_releases_template_is_brought_over_without_a_reload`,
  and the four names that already stood.

### Each name replaced, and by what

- `run_coordinated_action` (SPEC:8303) is `the_end_of_the_run`
  (`src/native/lock/index_writer_forward_after_the_run.rs:246`),
  whose `CoordinatedRun::Killed` arm at `:255` calls `end_as_git_ended`,
  which is what the sentence says the coordinated route does.
- `integrate_and_push_awaiting` (SPEC:15848) is `reconcile_divergent_push_awaiting`
  (`src/native/push/auto_push_reconcile_awaiting.rs:175`),
  the awaited one;
  `integrate_and_push`
  (`src/native/push/auto_push_reconcile.rs:177`) is the route a command takes onto the runtime,
  which the next sentence of the same paragraph already names.
- `two_releases_write_one_unit_text_naming_the_link` is `a_release_change_of_every_kind_changes_no_unit_text`
  (`src/native/service/service_provision_tests.rs:851`),
  the control of the four ways a release changes.
- `a_release_change_moves_the_link_and_asks_the_manager_nothing` is `a_moved_program_moves_only_the_link`
  (`:801`),
  the control that moves the link of an upgrade and leaves the installation one the manager read.
- `an_installation_whose_link_names_another_program_is_not_in_place` is
  `units_are_in_place_only_when_they_match_and_the_socket_exists` (`:582`),
  the control of what `in_place` does answer,
  beside the reworded sentence;
  no control could bear the retired name.
- `a_link_naming_a_removed_program_is_pointed_at_this_program` is
  `a_machine_carrying_either_earlier_releases_template_is_brought_over_without_a_reload` (`:1023`),
  which is the control that reads back the pointer `point_earlier_releases_pointer` writes.
- `README.md:1111` `zfs_bclone_wait_dirty` is not a name of this program:
  it is an OpenZFS module parameter,
  which `doc/troubleshooting/zfs-block-cloning-waits-for-a-freshly-written-source-to-sync.md`
  reads as a switch (`zfs_bclone_wait_dirty` 1).
  The name stays and the sentence now says so:
  "while the pool's `zfs_bclone_wait_dirty` is 1,
  its default".
  It is therefore not on the retired list,
  whose subject is a name a document promises a release file defines.

### The guard over the documents: a list, and why that leaves less code

The brief allows either reading every backticked name a document follows with a path,
or naming the control for the list it holds.
This round took the second,
and the reason is measured:
a scan of `main`'s two documents that asks each backticked name followed by a path for a `fn` of that file
reports 28 names in no release file,
of which six are the names this round mends.
The widened control would therefore have stayed red on 22 places of passages that no round of this task may touch,
and it could not have gone green without mending documents outside this task.

Naming the control for its list costs one function name and one sentence of module doc.
The widening would cost the scan,
a ledger and 22 document amendments.
That is why the second leaves less code outside test files,
and it is also the only answer that says something true about what the control reads.

The control is `every_word_of_the_list_the_documents_point_a_reader_at_is_one_a_release_file_defines`;
its module doc says the first list is a list,
gives the figure,
and says what a reader has to check;
and the six retired names are on `THE_NAMES_NO_RELEASE_FILE_DEFINES` with the name or control that
stands where each did,
so the same control fails if a document says one again.

### The printed command, and the guard over printed commands

`no_service_and_no_manager` spells `program` through `crate::shell_quote::shell_quote` once and prints
that spelling in both places the sentence names the path.
`shell_quote` prints a value whose bytes are all bare as the value itself
(`src/native/worktree/shell_quote.rs:100`,
`reads_as_bare`),
so an ordinary install path is printed as it was;
a path that holds a space,
a quote,
a `$` or a control character is printed as one word that bash,
zsh,
ksh and fish read back,
which is what the quoter was measured on.

The guard reads the shape it did not read before:
a backticked segment whose first word is a
placeholder and which holds a word beginning with a dash after it is a command,
and its program's own word is accepted only where a name the file bound to `shell_quote` (or to one of the two operand
builders) spells it as one word.
A segment that opens with a placeholder and holds no option word (`{slot}` alone,
a record's fields,
`{key} = {value}`) is a value and is still not read;
the guard's doc says both.
The crate's own command words that the new reading reaches are fifteen places in eight files,
each on `KEPT_PLACES` under `the-words-of-a-command`,
`unit-name` or `an-option-or-its-value`,
with the count the scan gives,
and none of them is a path a session chose.

## The controls, red then green

Every log is in the run's `keep/` folder,
named for the tree it was taken on.

### `landing::service_messages_of_no_service_and_no_manager::tests::a_program_path_with_a_space_is_one_word_of_the_printed_command`

The control reads the line the program printed,
takes the backticked command that ends with `--version`,
and reads its words through `testing/a_printed_command_and_its_words`'s `expect_words`,
the parser that reads a printed command the way a shell does and runs nothing.

Red,
with the quoter taken out of the message (`keep/red-arm-1-message-bare-and-guard-shape-unread.log`):

```text
the printed command reads back as the program's path and its option: "the command \"/opt/two words/
monochromatic-git-policy-cli --version\" reads as [[47, 111, 112, 116, 47, 116, 119, 111],
[119, 111, 114, 100, 115, 47, ...], [45, 45, 118, 101, 114, 115, 105, 111, 110]]"
```

That is `/opt/two` and `words/monochromatic-git-policy-cli` where a shell was given one word.

Green in `keep/test-1-modules-on-commit-95233498af-red-document-guard.log` and in
`keep/test-2-green-after-the-merge-of-9d6aeef2e9.log`.

### `source_guard::every_printed_command_ends_its_options_first_tests::the_scan_finds_a_program_word_printed_bare_and_passes_a_quoted_one`

A planted pair in a fixture tree:
one file prints `{program} --version` bare,
one binds `crate::shell_quote::shell_quote` first.

Red in the same log:

```text
assertion `left == right` failed: the program printed from a name is read, and the one the quoter
spelled is not a finding
  left: []
 right: ["bare_program.rs: prints 1 placeholder(s) with no mark and no builder and is not on the list"]
```

The crate's own scan went red with the same arm,
which is the second direction of the same check:
its message lists exactly the fifteen places this round's ledger adds,
`worktree/worktree_remove_reports.rs` with 5 against 4,
`worktree_clone_binding_record/add_state_commands.rs` with 3 against 2,
`worktree_clone_slot_state/slot_state_next_actions.rs` with 21 against 17,
and `lfs/lfs_pre_push.rs`,
`worktree/worktree_removal_goes_around_a_foreign_volume.rs`,
`handler_mode_argument_refusals.rs`,
`handler_mode_dispatch.rs` and `mount_path_descendant_mode_refusals.rs` each with a count against none.

Green in `test-1` and `test-2`.

### The document guard, red on `main`'s documents and green on this branch's

`every_word_of_the_list_the_documents_point_a_reader_at_is_one_a_release_file_defines` and
`no_release_document_and_no_release_source_names_a_name_that_is_gone`.

Red in `keep/red-arm-2-document-guard-on-mains-documents.log`,
whose tree is this branch's code with `0cbbc41348`'s `SPEC.md` and `README.md`:
two tests run,
one failed,
and the failure names the six retired names one by one,
each with the name that stands instead.

Green in `test-1` (the tree held the mended documents,
uncommitted in the snapshot) and in `test-2`
(they are in the commit).

## The suites, and each log

Every call named `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex` and ran in
`systemd-run --user --scope --slice=agent-work.slice` with its own bound.
The machine was `yp-r1`,
made by the first call and destroyed by the last.
A rented call pushes the worktree,
so an uncommitted change travels with it;
the report says which tree each log belongs to for that reason.

- `check-1-on-commit-95233498af.log`:
  `95233498af` plus this round's then-uncommitted documents.
  `native:rented:check` exited 0,
  `Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 52s`,
  5,806 MiB at its highest.
- `test-1-modules-on-commit-95233498af-red-document-guard.log`:
  the same tree.
  Its name says which arm it was made for;
  the tree it took carried the mended documents already,
  so the arm it holds is green,
  and the arm that log was named for is `red-arm-2` below.
  `native:rented:test` over `source_guard::`,
  `landing::service_messages`,
  `landing::service_commit_input_notes_and_embedded_commit` and `commit::commit_stop_reason`:
  `307 tests run: 307 passed, 11861 skipped` in 20.4 s.
- `red-arm-1-message-bare-and-guard-shape-unread.log`:
  the same commit with the quoter taken out of the message and `the_command_a_placeholder_opens` answering `false`.
  `11 tests run: 8 passed, 3 failed`,
  the three named above.
- `red-arm-2-document-guard-on-mains-documents.log`:
  this branch's code with `0cbbc41348`'s two documents.
  `2 tests run: 1 passed, 1 failed`.
- `check-2-after-the-merge-of-9d6aeef2e9.log`:
  `a1700ead69`,
  the merge of `origin/main` at `9d6aeef2e9`.
  `native:rented:check` exited 0,
  `Finished ... in 18.89s`,
  and the call's own changed-sources line names every file the merge brought and both of this round's documents.
- `clippy-1-after-the-merge-of-9d6aeef2e9.log`:
  the same tree.
  `native:rented:clippy` exited 0,
  `Finished ... in 1m 32s`,
  6,063 MiB at its highest.
- `test-2-green-after-the-merge-of-9d6aeef2e9.log`:
  the same tree,
  the same four filter words:
  `307 tests run: 307 passed, 11873 skipped` in 20.5 s.
- `format-rust-check.log`:
  `mise run //package/git-policy/cli:format:rust -- --check` exited 0 and printed nothing after its own command line.
- `branch-scan-before-push.log`:
  `mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh` exited 0,
  `354 added lines, 0 new file names, 83 commit message lines`,
  and `nothing of a refusing class`.
- `destroy-yp-r1.log`:
  `native:rented:destroy` exited 0 and printed `'yp-r1' is destroyed and nothing of it is left`.
- `listing-before.txt` and `listing-after.txt`:
  `mise exec -- mvm --backend ovh list --prefix yp-`.
  Two lines before,
  two lines after,
  and no line of either names a `yp-` machine,
  so no machine of this round's prefix stands.
- `tokei-outside-test-files-2026-12-02.txt`:
  the size measurement below.
- `spec-final-render.html` and `readme-final-render.html`:
  both changed Markdown files rendered with `pandoc --from=gfm --to=html5`,
  and each mended passage read back out of the render.
- `quotations-checked-2026-12-02.txt`:
  the script that read the two printed sentences out of the code
  and compared them with SPEC's quotations,
  and its answer.
- `red-arm-service_messages_of_no_service_and_no_manager.rs`,
  `red-arm-every_printed_command_ends_its_options_first_tests.rs`,
  `mended-every_printed_command_ends_its_options_first_tests.rs`,
  `SPEC-mended-4a0dfbcca6.md`,
  `README-mended-4a0dfbcca6.md`:
  the files the two red arms were made from,
  kept so a reader can see what was taken out and that the mend came back byte for byte.

No run of this round failed for a reason other than a red arm's three controls,
and no log was written over:
each arm has its own name.

## The size budget

Outside test files this round changes one Rust file,
`src/native/landing/service_messages_of_no_service_and_no_manager.rs`:
`git diff --numstat` gives 12 lines added and 2 removed,
of which the code is one `let` binding and two `{quoted_program}` words
and the rest is the comment block this crate's guide asks for.
The test files it changes are exempt:
the message's control,
the guard's control and the two guards' own records.

`tokei package/git-policy/cli --types Rust --exclude '*_tests.rs' --exclude '*_test.rs' --exclude
'tests'` on the tree this page lands on:
335,282 lines of code in 2,644 files,
against the budget's ceiling of about 500,000.
The count on `95233498af`,
before this round's merge of `origin/main`,
was 335,220 in 2,643 files;
the growth is the merge's,
and this round's own code outside test files is the 12 added and 2 removed above.

Nothing was cut:
no state's code was removed here,
because every file this round changed outside test files was already the least code that states its case,
and the one expression it adds is what makes a printed command survive a path with a space in it.

## What this round chose that the brief did not decide

1. Both occurrences of the path in the no-service sentence take the quoter,
   not only the `--version` command.
   The brief speaks of "the printed `--version` command";
   the sentence names the same path twice,
   once for the person to identify and once to run,
   and `SPEC.md:17824` says every path is quoted for a shell.
   The way not taken:
   quote only the command,
   which leaves one bare path in a passage that says none is.
   Cost of the way taken:
   none a reader sees,
   since a plain path prints as it was;
   cost of the other:
   a passage that stays overstated.
2. The guard's recognition of the new shape is "a placeholder first and an option word after it".
   The way not taken:
   read every segment that opens with a placeholder,
   which reports 59 segments of this crate,
   almost all of them values (`{key} = {value}`,
   a record's fields,
   a TypeScript shape) and none of them a command.
   Cost of the way taken:
   a command that opens with a placeholder and holds no option word (`{program} push`) is not read,
   and the guard's doc says so.
3. Fifteen places of the crate's own command words went on `KEPT_PLACES` rather than through a builder.
   Each is a word this crate writes itself (`SETTLING_COMMAND_WORDS`,
   `prune_command`'s answer,
   `root_modes_name()`,
   `ssh-add`),
   so no path a session chose stands there.
   The way not taken:
   quote or mark them too,
   which changes fourteen printed sentences outside this task's files.
4. `SPEC.md`'s `in_place` sentence was reworded,
   which the brief did not name.
   It is the sentence the fourth retired name belonged to,
   and leaving it would have put a false sentence beside a true list.

## What was not verified, and why

- Nothing of the crate was compiled on this workstation,
  as the project's decision requires;
  every check,
  lint and test above ran on the rented machine.
- No guest arm,
  no ZFS arm,
  no binary-target run and no whole container gate:
  this round changes no ZFS,
  removal,
  guest or executable-level path,
  and the guide leaves the whole gate to `main`.
  The binary target's own controls do not read the words this round changed:
  the search for the sentence
  (`rg 'Nothing was listening for the commit service' -g '*_tests.rs' src/native`) finds no file of it.
- The `markdown/semantic-line-breaks-at-no-boundary` warnings the repository linter reports on the
  files this round touched stand on lines `main` wrote;
  every finding on a line this round wrote is gone,
  and `markdown/semantic-line-breaks` at `SPEC.md:17878` is the same sentence `main` has carried
  since before this round (its parenthetical about quoting,
  which this round did not touch).
- The linter's `rust/avoidable-closure` rule could not run in this environment:
  `cargo dylint` exits 1 with `environment variable not found: RUSTUP_TOOLCHAIN`,
  which is the rule's own tooling and not a finding;
  the same failure stands on a tree this round never touched,
  and no file this round changed is a closure.
- Nothing measured the quoter against a shell in this round:
  the four shells' reading of its form is the module's own measurement (`worktree/shell_quote.rs`,
  its doc,
  and `shell_quote_tests.rs`),
  which this round read and did not repeat.

## What was not run, and why

- `native:rented:test:binary`:
  no control of the executable's target reads a sentence this round changed,
  by the search above.
- The whole library:
  the guide leaves a whole-library run to the gate on `main`,
  and this round ran the module of every file it changed and of every control that asserts the same words.
- No mutation campaign and no release:
  both are paused or the coordinator's.

## Nothing of this round is left running

No process,
unit,
container or guest of this round stands.
The rented machine `yp-r1` was destroyed,
and its own task answered `nothing of it is left`;
the listing of the round's prefix holds no machine;
`ps` of this account names no process of the machine;
and `systemctl --user --no-ask-password list-units --type=scope --all` lists none of the nine scopes this round's calls ran in,
each of which ended with its call and whose exit status is in the log above.
Two failed scopes of another round's probe stand in that list and are not this round's:
their process numbers are older than every call of this round,
and each one names a `podman` probe of a different package.

## Files this round touched

- `package/git-policy/cli/src/native/landing/service_messages_of_no_service_and_no_manager.rs`:
  the path through the quoter.
- `package/git-policy/cli/src/native/landing/service_messages_of_no_service_and_no_manager_tests.rs`:
  the control for a path that holds a space.
- `package/git-policy/cli/src/native/source_guard/every_printed_command_ends_its_options_first_tests.rs`:
  the new shape,
  its quoter rule,
  the ledger's fifteen places,
  its class's reason,
  and its control.
- `package/git-policy/cli/src/native/source_guard/a_name_a_document_names_is_one_a_release_file_defines_tests.rs`:
  the control's name,
  its module doc's scope,
  and the six retired names.
- `package/git-policy/cli/SPEC.md`:
  the carried record,
  the two refusals,
  the install paragraph,
  the test list and `run_coordinated_action`,
  `integrate_and_push_awaiting`.
- `package/git-policy/cli/README.md`:
  the pool parameter's sentence.
- This page,
  and the sentences of it that the final tree's measurements brought up to date,
  in a commit of its own after the checks:
  it is Markdown under `doc/`,
  the document-name guard reads `README.md` and `SPEC.md` alone,
  and no Rust file is touched by it,
  so it changes no check's subject.

No file outside `package/git-policy/cli/` is changed by this round;
the merge brought other rounds' files and this round touched none of them.
