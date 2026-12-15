# The parked questions of batches 22 to 28 triaged (2026-12-15)

This file triages the 28 groups of batches 22 to 28 of
`doc/handover/questions-for-the-owner-sorted-2026-12-15/the-live-entries-grouped-into-batches.md`
against the source entries and the tree at commit `ab3492243a`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

Five of the 28 groups hold parts of different classes,
so the counts below are of the 36 classified parts.
The 28 groups are all present.

- `ask`:
  3
- `settled by a rule`:
  0
- `settled by a record`:
  5
- `a pick with the veto open`:
  26
- `overtaken`:
  2

### Group 83

Class:
`settled by a record`

The owner's recorded answer in
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`
lines 19 and 45 to 53 is "End the plan at once,
say so once (Recommended)",
with retries kept only for an address that might come back.
`package/git-policy/cli/SPEC.md` lines 13065 to 13102 applies that answer,
including the word `DISABLED` which still ends the plan,
and issue 6320 closed on 2026-12-02.
Source entry:
`lines-5577-to-8296.md` lines 681 to 692.

### Group 84

Class:
`a pick with the veto open`

Picked:
discovery tries the remaining sockets when the newest is stale;
it stands in `package/kwin/key-helper/src/nvim.ts` lines 157 to 165 and 253 to 269,
merged in commit `a165b4665e` with issue 1372 closed on 2026-11-10;
undoing it takes reverting to one attempt at the newest socket.
Source entry:
`lines-5577-to-8296.md` lines 694 to 702.

### Group 85

Class:
`a pick with the veto open`

Picked:
a post's dates compare calendar days in the git author's own offset,
carried through `ResolvedDates` and the build manifest;
it stands in `package/ssg/aquati.cat/src/lib/date-divergence.ts` lines 57 to 85
and 131 to 138,
`git-dates.ts` lines 108 to 117 and `cache.ts` line 42,
with issue 1555 closed on 2026-11-10;
undoing it takes comparing in the building machine's zone instead.
Source entry:
`lines-5577-to-8296.md` lines 704 to 714.

### Group 86

Class:
`a pick with the veto open`

Picked:
`@lezer/json` joins the catalog and the site package;
it stands at `pnpm-workspace.yaml` line 77 and `package/ssg/aquati.cat/package.json` line 38,
with issue 1557 closed on 2026-11-10;
undoing it takes dropping the alias and leaving JSON fences unstyled.
Source entry:
`lines-5577-to-8296.md` lines 716 to 723.

### Group 87

Class:
`a pick with the veto open`

Picked:
alert labels and brand-image alt are written in Catalan and Chinese,
and `lang` is passed into the MDX component scope;
it stands in `package/ssg/aquati.cat/src/i18n/ca/index.ts` lines 23 to 28,
`src/i18n/zh/index.ts` lines 23 to 28 and `src/lib/markdown.ts` lines 49 to 82,
with issue 1541 closed on 2026-11-10;
undoing it takes keeping English labels on every language.
Source entry:
`lines-5577-to-8296.md` lines 725 to 734.

### Group 88

Class:
`a pick with the veto open`

Picked:
the dark-theme dropdown shadow is `rgb(0 0 0 / 45%)`
while the light theme keeps its earlier alpha;
it stands at `package/ssg/aquati.cat/src/style/tokens.ts` lines 77 to 78
and 132 to 133 and `src/component/site-search.ts` line 199,
with issue 1549 closed on 2026-11-10;
undoing it takes picking another value.
Source entry:
`lines-5577-to-8296.md` lines 736 to 744.

### Group 89

Class:
`a pick with the veto open`

Picked:
`fix` refuses a worktree whose Git directory is on another file system
before it writes anything;
it stands in
`package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/direct_fix_install_journal.rs`
lines 269 to 318 and 326 to 359 and `package/git-policy/cli/SPEC.md` lines 19515 to 19517,
while the entry records the refusal had not been exercised by a test
and a search of the crate's test files found no test naming `OtherFileSystem`;
undoing it takes falling back to a copy,
which loses the guarantee that a kill cannot leave a half-written file.
Source entry:
`lines-5577-to-8296.md` lines 757 to 767.

### Group 90

Class:
`a pick with the veto open`

Picked:
the audit line for `git worktree remove` keeps its count of changed tracked files;
it stands in
`package/git-policy/cli/src/saving_copies_of_what_a_command_would_throw_away/the_facts_one_worktree_removal_audit_line_carries/worktree_audit.rs`
lines 2 to 23 and 84 to 113 and `package/git-policy/cli/SPEC.md` lines 28129 to 28145,
and the entry gives its cost as 0.09 s against 0.73 s for the removal;
undoing it takes dropping the count and keeping the line to two file reads.
Source entry:
`lines-5577-to-8296.md` lines 795 to 802.

### Group 91

Class:
`a pick with the veto open`

Picked:
`search-shadow link` leaves an entry in place,
names it on stderr and exits 0,
taking over only a link to this program,
a shadow of any version,
or `.../search-shadow`;
it stands in `package/search-shadow/cli/src/link.rs` lines 155 to 208 and 353 to 482
and `src/cli.rs` lines 313 to 341,
and `README.md` lines 1207 and 1269;
undoing it takes making a conflict exit non-zero or refuse the whole run.
Source entry:
`lines-5577-to-8296.md` lines 804 to 816.

### Group 92

Class:
`a pick with the veto open`

Picked:
`forbidden-strings --all` prints that tracked files hidden by `.gitignore` were not covered
and keeps its exit status when it cannot read a repository's index;
it stands in `package/forbidden-strings/cli/src/lib.rs` lines 925 to 932,
`src/walk.rs` lines 494 to 500 and `README.md` lines 938 to 945,
and the entry takes the owner's rule "Commits should never fail."
as its reason;
undoing it takes making that case a failure.
Source entry:
`lines-5577-to-8296.md` lines 818 to 827.

### Group 93

Class:
`a pick with the veto open`

Picked:
a commit whose command died in the gap between landing and its checks stays local and held;
the reversal merged in commit `1dbf4354f7` and its settlement and held line stand in
`package/git-policy/cli/src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/service_handoff_push_notices.rs`
lines 41 to 105,
166 to 181 and 228 to 282 and its tests,
while `README.md` lines 674 to 684 and `SPEC.md` lines 11914 to 11916 still state
that such a commit holds nothing back and `SPEC.md` lines 20579 to 20592 state that it stays held;
undoing it takes writing `push it` and letting a commit whose check never ran be pushed.
Source entry:
`lines-5577-to-8296.md` lines 842 to 859.

### Group 94

Class:
`overtaken`

The entry describes the first trash hand-over waiting for a service that is not running
bounded by the commit path's start wait,
measured at 12.1 s once per repository;
the state has changed:
`package/git-policy/cli/SPEC.md` lines 2149 to 2152
and 14379 to 14390 say that wake waits `HAND_OVER_GREETING_WAIT` (2 seconds)
and never the commit's `START_WAIT` (ten seconds),
`package/git-policy/cli/src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_hand_over.rs`
lines 168 to 185 passes `HAND_OVER_GREETING_WAIT`,
and `.../how_long_the_program_waits_for_git_steps/longest_waits.rs` line 107 gives it as 2 seconds;
commit `b9ce2db960` of 2026-11-11 is the bound change.
Source entry:
`lines-5577-to-8296.md` lines 873 to 883.

### Group 95

Class:
`a pick with the veto open`

Picked:
a process's recorded name keeps the kernel's bytes and each sentence escapes it through the shared function;
it stands in
`package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line.rs`
lines 1 to 143,
in
`package/starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder.rs`
lines 380 to 389 where the record keeps the trimmed text,
and in `process_use_targets_and_answers.rs` lines 73 to 80;
undoing it takes escaping in the record as well,
which another crate reading it would see.
Source entry:
`lines-5577-to-8296.md` lines 1031 to 1048.

### Group 96

Class:
`a pick with the veto open`

Picked:
`cargo-shadow` asks its route question five times,
200 ms apart,
spanning 0.800 s;
it stands in `package/cargo-shadow/cli/src/control_group_route_discovery.rs` lines 347 to 401
and `package/cargo-shadow/cli/README.md` lines 4749 to 4794 and 4905 to 4921,
with the one ask where no manager can be reached measured there,
and issue 6629 is still open;
undoing it takes returning to three asks 50 ms apart,
which failed 142 ms into a measured reexec.
Source entry:
`lines-5577-to-8296.md` lines 1050 to 1074.

### Group 97

Class:
`a pick with the veto open`

Picked:
a `file-uses` line whose words name a folder is refused by naming that folder
for every spelling of its gaps;
it stands in `package/linter/monochromatic-lint/README.md` lines 2368 to 2373
and 2386 to 2393 and `src/layout_allow_entries_arrows.rs` lines 231 to 343;
undoing it takes splitting by gap,
using the word-count sentence for re-spaceable gaps.
Source entry:
`lines-5577-to-8296.md` lines 1076 to 1088.

### Group 98

Class:
`overtaken`

The entry describes a doubled gap beside a name being read as the name without the gap's whitespace,
so a name beginning with whitespace would be read as the name without it;
the current reader offers the written text first and then takes the leading whitespace run one character at a time,
keeping a name's own leading whitespace,
as `package/linter/monochromatic-lint/README.md` lines 2644 to 2651 and 2669 to 2676 say,
in commits `9835f5df2d` and `a59c503f97` of 2026-11-27,
with the controls at `src/layout_allow_list_tests.rs` lines 1605 to 1632.
Source entry:
`lines-5577-to-8296.md` lines 1090 to 1100.

### Group 99

Class:
`a pick with the veto open`

Picked:
no resolved merge answer holds a copy of a line a side deleted,
with that bound read for every shape of region;
it stands in `package/git-policy/cli/README.md` lines 6664 to 6698,
merged in commit `85be73acf1` of 2026-11-27,
with the code in
`package/git-policy/cli/src/combining_two_versions_of_the_same_file/merging_text_by_line_and_by_word/word_merge_deleted_lines.rs`
lines 1 to 29 and 334 to 400;
undoing it takes keeping the exception and stating it in `README.md`,
which lets 21 more seed answers resolve while a side's removed text lands with no marker.
Source entry:
`lines-5577-to-8296.md` lines 1102 to 1123.

### Group 100

Class:
`a pick with the veto open`

Picked:
the Rust row stops declaring `rustup`;
it stands at `chromapm.plan.jsonc` lines 161 to 168 and 169 to 202,
with issue 6626 closed on 2026-11-27;
undoing it takes teaching the route to link the manager's own program into the exposure folder.
Source entry:
`lines-8297-to-10840.md` lines 28 to 57.

### Group 101

Class:
`a pick with the veto open`

Picked:
the Rust row declares the `rustfmt` component so its two format programs resolve;
it stands at `chromapm.plan.jsonc` lines 161 to 193,
with issue 6630 closed on 2026-11-27;
undoing it takes dropping the two bins and relying on another copy on `PATH`.
Source entry:
`lines-8297-to-10840.md` lines 58 to 83.

### Group 102

Class:
`ask`

Part:
whether a linter command spells a folder name that holds an unseen character.

Header:
`Raw command`

Context:
Today the linter's command builder `link_command` writes the paths through `shown`
without spelling a character that prints as nothing
(`package/linter/monochromatic-lint/src/layout_link_entries.rs` lines 122 to 139),
while the README says every message about such a character spells it and says where it stands
(`package/linter/monochromatic-lint/README.md` lines 2727 to 2735);
the entry records that no round had built any of its three choices when it was written,
and it changes only the message and command a person copies,
not a verdict.
Source entry:
`lines-8297-to-10840.md` lines 84 to 127 (questions lines 8448 to 8489).

Options:
- Sentences spell the name,
  and a command keeps it raw and says in words that it holds such a character
  (the coordinating session's pick).
  How it works:
  sentences spell the name as the README already promises;
  the command keeps the raw name and adds a sentence that it holds such a character.
  Changes for good:
  the command text still carries the raw character while the sentence warns about it.
  Pros:
  the command works when copied.
  Cons:
  the raw character still reaches the terminal inside the command's text.
- Spell the name everywhere,
  commands too.
  How it works:
  sentences and commands both apply the spelling.
  Changes for good:
  nothing raw reaches a terminal,
  but a copied command names a folder that is not there.
  Pros:
  nothing raw reaches the terminal.
  Cons:
  the copied command fails,
  so the message has to say how to type the real name.
- Leave the messages as they are.
  How it works:
  no change to the linter's words.
  Changes for good:
  none;
  the work is not done.
  Pros:
  no work.
  Cons:
  the README's promise that every message spells such a character is then false.

Ranking,
best first:
sentences spell and command raw > spell everywhere > leave them.
The first ranks above the second because the first keeps the copied command usable
and the second gives a copied command that names a folder not there;
the second ranks above the third because the second still tells a person what the name holds
where the third prints it unseen.

Source lines:
`lines-8297-to-10840.md` lines 84 to 127;
`package/linter/monochromatic-lint/src/layout_link_entries.rs` lines 122 to 139;
`package/linter/monochromatic-lint/README.md` lines 2727 to 2735.

#### Part: leaving U+2800 as written

Class:
`a pick with the veto open`

Picked:
the linter leaves the Braille blank cell U+2800 as written;
it stands in `package/linter/monochromatic-lint/README.md` lines 2774 to 2781
and `src/layout_unseen_characters_tests.rs` lines 258 to 263,
and the same entry's corrected sentence about a loop in a folder with no module file
stands at `README.md` lines 2613 to 2614;
undoing it takes adding U+2800 to the unseen set by hand,
which ties that set to a list of the linter's own beside Unicode's.
Source entry:
`lines-8297-to-10840.md` lines 398 to 421 (questions lines 8950 to 8955).

### Group 103

Class:
`settled by a record`

The slot command behind a `!` alias whose shell's directory Git could not be asked is already refused.
The owner's answers of 2026-11-26 are in the decision file:
`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md` lines 24 to 36,
55 to 62,
78 to 83 and 93 to 99 refuse every slot command the wrapper cannot prove safe,
and the refusal stands in `package/git-policy/cli/SPEC.md` lines 6009 to 6018
and
`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_zfs_slot_commands_the_unread_place.rs`
lines 1 to 167.
Source entry:
`lines-8297-to-10840.md` lines 129 to 155 (questions lines 8495 to 8518).

#### Part: the guard in the same alias failure state

Class:
`ask`

Header:
`Alias guard`

Context:
When Git cannot be asked where a `!` alias's shell runs,
the slot refusal refuses a slot command,
but a guarded command is still judged for the caller's own worktree:
`package/git-policy/cli/src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/guarded_forwarded_command.rs`
lines 189 to 235 pass a missing shell directory into the guarded facts,
and the entry records that the round built neither way and left the behavior as it was,
with no record saying the guard may refuse what it cannot place.
This changes how a guarded command behind such an alias is judged when one start of Git fails.
Source entry:
`lines-8297-to-10840.md` lines 157 to 183 (questions lines 8519 to 8543).

Options:
- Refuse a guarded command behind such an alias when the ask fails.
  How it works:
  the guard refuses the guarded command when the shell directory cannot be read.
  Changes for good:
  the hole closes.
  Pros:
  a guarded command aimed at another worktree is no longer judged for the caller's.
  Cons:
  false refusal of every such command whenever one start of Git fails,
  and no record says the guard may refuse what it cannot place.
- Leave it.
  How it works:
  the guard keeps judging the caller's own worktree.
  Changes for good:
  none,
  the current behavior remains.
  Pros:
  the guard refuses only what it can prove.
  Cons:
  in that failure state a guarded command aimed at another worktree is judged for the caller's.

Ranking,
best first:
refuse when the ask fails > leave it.
Refuse ranks above leave because the entry's coordinating session judges a command
judged for the wrong worktree to be the failure this release set out to end,
and a refusal can be typed again.

Source lines:
`lines-8297-to-10840.md` lines 157 to 183;
`package/git-policy/cli/src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/guarded_forwarded_command.rs`
lines 189 to 235.

### Group 104

Class:
`ask`

Part:
what the forbidden-strings scanner does with a link given by name.

Header:
`Named links`

Context:
The scanner names a candidate and reads it with `read_with_binary_check`
(`package/forbidden-strings/cli/src/candidate_file_scan.rs` lines 155 to 171),
so a named link to a file is read through and a named link to a folder gives one read error;
the workflow now writes and scans each link's stored target text separately
(`package/monorepo-task/core-exec/src/forbidden-strings-scan-links.ts` lines 1 to 13
and `package/forbidden-strings/cli/README.md` lines 887 to 907).
The entry records that each option needs a release of the scanner,
which is not an alpha and is asked first,
and the coordinating session's ranking puts scanning the name and target text first while the taken option is leave it.
This changes what the security gate inspects and its output shape.
Source entry:
`lines-8297-to-10840.md` lines 184 to 218 (questions lines 8567 to 8599).

Options:
- Scan a link's own name and target text and never follow it.
  How it works:
  the scanner reads the link's own name and stored target text without following the link.
  Changes for good:
  a new output shape in the security gate and a link to a file is no longer read through.
  Pros:
  the most is inspected,
  and what Git stores is inspected without following anything outside the repository.
  Cons:
  a new output shape in a security gate,
  and a link to a file no longer reads its content through.
- Leave it.
  How it works:
  keep reading a named candidate through,
  as today.
  Changes for good:
  none,
  no release.
  Pros:
  no release;
  a link to a file is still read through.
  Cons:
  any other caller that lists a folder link gets one read error for it.
- Leave links out of named arguments as the walk does.
  How it works:
  skip links in named arguments the way the walk skips them.
  Changes for good:
  no read error.
  Pros:
  no read error for a folder link.
  Cons:
  a link to a file is no longer read through.

Ranking,
best first:
scan name and target text > leave it > leave links out.
The first ranks above the second because the first inspects what Git stores
and follows nothing outside the repository;
the second ranks above the third because the third inspects least.

Source lines:
`lines-8297-to-10840.md` lines 184 to 218;
`package/forbidden-strings/cli/src/candidate_file_scan.rs` lines 155 to 171;
`package/forbidden-strings/cli/README.md` lines 887 to 907;
`package/monorepo-task/core-exec/src/forbidden-strings-scan-links.ts` lines 1 to 13.

#### Part: the scanner workflow behavior recorded by issue 6640

Class:
`settled by a record`

The entry asks no question and only records workflow behavior around links.
Issue 6640 is closed by merge `bed3564da4` of 2026-11-28,
and the current program holds the stated behavior.
`package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts` lines 1 to 13 and 66 to 70 hold it,
as does `package/monorepo-task/core-exec/src/forbidden-strings-scan-links.ts` lines 1 to 13:
the two link steps run after a failure and not after a cancellation,
each link's stored target text is scanned,
and the index listing uses Git's own objects.
Source entry:
`lines-8297-to-10840.md` lines 546 to 561 (questions lines 9131 to 9138).

### Group 105

Class:
`a pick with the veto open`

Picked:
the seven readings and messages of the alpha.22 fix round stand
(the raw reading wins where one text is the line for two folders;
the second reading takes the whole trailing whitespace run and the leading run one character at a time;
a dead line holding an unseen character is told to be deleted while the sentence still names it and its place;
a key line whose edit still is not a list line is told to be deleted;
a line over five words whose first folder word is absolute or holds a backslash is refused for that cause before its count;
a six-word line refused for a spaced folder is not told it would read as a `file-uses` line;
and the help of a dead `uses` line spells the folder's name in the sentence saying what the name holds);
it stands in `package/linter/monochromatic-lint/README.md` lines 2377 to 2415
and `src/layout_allow_entries_arrows.rs` lines 231 to 343;
undoing it takes reverting each to the way not taken listed in the entry.
Source entry:
`lines-8297-to-10840.md` lines 220 to 261 (questions lines 8748 to 8775).

### Group 106

Class:
`a pick with the veto open`

Picked:
the driver refuses an `edit` or `write` call on a main-checkout path before it lands;
it stands in `package/pi-shared/subagent-driver/README.md` lines 813 to 886
and was merged in commit `6037c4e0f8` with issue 6636 closed on 2026-11-28;
undoing it takes removing the guard extension and leaving only the brief's wording,
which had already failed twice in one day in the entry's account.
Source entry:
`lines-8297-to-10840.md` lines 263 to 285 (questions lines 8776 to 8792).

### Group 107

Class:
`a pick with the veto open`

Picked:
the `cargo-shadow` route-question fixes stand
(the host read counts only transports the ask can take;
a manager's own refusal ends the asking and a failure to reach the manager is asked again
unless a real reexec shows the answer inside its window;
the README and package document name every state where the span is spent;
plus the alpha.16 round's confirming ask after a refused start,
asking where the slice is before starting it,
counting the transports of both systemd versions met here,
and a file of its own for the one ask);
it stands in `package/cargo-shadow/cli/README.md` lines 4796 to 4921,
`src/control_group_route_discovery.rs` lines 347 to 401,
and `src/control_group_route_manager_reach.rs` lines 1 to 20;
undoing it takes accepting the wait everywhere and correcting only the sentences,
which costs about 0.9 s on every call that asks.
Source entries:
`lines-8297-to-10840.md` lines 287 to 319 and 422 to 437
(questions lines 8795 to 8819 and 8969 to 8975).

### Group 108

Class:
`a pick with the veto open`

Picked:
a slot command at a directory that resolves to no repository reaches Git unchanged;
it stands in
`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_zfs_slot_commands.rs`
lines 354 to 378 and 436 to 443,
where a missing common directory lets the command through;
undoing it takes refusing every slot command whose directory Git cannot resolve,
which would also refuse `git worktree prune` typed where there is no repository at all.
Source entry:
`lines-8297-to-10840.md` lines 321 to 342 (questions lines 8899 to 8908).

### Group 109

Class:
`a pick with the veto open`

Picked:
the wrapper judges a command behind a `!git` alias in the one state the nested Git is in,
the files of the place its words reach with the index and `HEAD` of the Git directory its shell inherited;
it stands in `package/git-policy/cli/SPEC.md` lines 27463 to 27477
and was merged in commit `229d5310eb` with issue 6641 closed on 2026-11-28,
and it gives up three commands that change nothing in real Git being refused in a dirty linked worktree;
undoing it takes measuring both places and refusing when either would be refused.
Source entries:
`lines-8297-to-10840.md` lines 344 to 382 and 584 to 620
(questions lines 8933 to 8939 and 9167 to 9196).

#### Part: the refusal sentence naming both places

Class:
`settled by a record`

The entry left a new sentence naming both the files' worktree and the index's Git directory for a decision;
commit `ef2206f5eb` of 2026-11-28 answers it,
and the current refusal in
`package/git-policy/cli/src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/rule_linked_worktree_dirty_refusal.rs`
lines 88 to 103 says "That place is two" and names both places,
with the reading in `policy_linked_worktree_the_places_it_judged.rs`.
Source entry:
`lines-8297-to-10840.md` lines 374 to 377 and 613 to 616.

### Group 110

Class:
`a pick with the veto open`

Picked:
the `final-newline` hint says at an `add` refused at `error` to run
`git monochromatic-git-policy-cli fix -- <path>` and stage with `git add -- <path>`,
and at a manual or pushed commit to edit the file and commit the correction;
it stands in `package/git-policy/cli/README.md` lines 4854 to 4865
and `src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/hints_after_a_finding.rs`
lines 110 to 142 and 160 to 168;
undoing it takes editing those hint texts and the README passage back.
Source entry:
`lines-8297-to-10840.md` lines 384 to 396 (questions lines 8940 to 8942).

#### Part: the direct check's staging clause

Class:
`a pick with the veto open`

Picked:
the direct check's sentence keeps a clause about staging and names both steps;
it stands in
`package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/hints_after_a_finding.rs`
lines 127 to 143 and `README.md` lines 4854 to 4862;
undoing it takes saying only "run `fix`,
then commit the file",
which says less about the index but drops the clause telling a person who does not want to commit yet what to do.
Source entry:
`lines-8297-to-10840.md` lines 1280 to 1305 (questions lines 10452 to 10527).

#### Part: the note guard reading `dbg!`

Class:
`settled by a record`

The entry itself records the question as built by commit `a73e08cf50` of 2026-11-28,
so it is not open;
the guard stands in
`package/git-policy/cli/src/checking_the_source_tree_against_the_rules/the_commit_path_writes_its_notes_off_its_thread_tests.rs`
lines 145 to 158,
where `dbg!` is one of `THE_TERSE_WAYS_TO_SAY_A_NOTE`.
Source entry:
`lines-8297-to-10840.md` lines 1306 to 1309.

#### Part: leaving `Ending::Refuse` in the enum

Class:
`a pick with the veto open`

Picked:
`Ending::Refuse` stays in the enum with docs saying no row uses it and why;
it stands in
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/holder_endings.rs`
lines 162 to 167,
391 and 460;
undoing it takes removing the variant and adjusting the table control whose subject it changes,
which the entry names as a design question of the forced arm's own round.
Source entry:
`lines-8297-to-10840.md` lines 1310 to 1313.
