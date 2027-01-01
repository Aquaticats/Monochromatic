# Discarding branches of November read against main, 2026-12-15

A Pi run wrote this page,
and nobody has checked it.
It is unapproved and non-final.
The owner declares completion.

Tried since with the installed 0.6.1-alpha.107,
on 2026-12-15:
three states are so.
`git rm -f --sparse` deletes an edit behind a skip-worktree mark (issue 6979,
being mended).
The executable bit behind an `assume-unchanged` mark (issue 6980) and a written path outside the worktree (issue 6981) are stated as known limits in the package's README.
Cargo's build folder stays exempt by the project's decision of 2026-12-15.

What:
the ten unmerged branches of 2026-11-11 to 2026-11-16 about commands that discard files,
and about what was saved before they run,
read against `main` on 2026-12-15.

Why:
several branches are rounds of one piece of work,
and the page `doc/planning/git-policy-cli-old-branches-judged-2026-11-11.md`
showed that a branch title and a test count alone settle nothing.

How:
read-only.
No code was changed,
nothing was built,
no test was run,
and no command of the repository was invoked to observe behaviour.
Behaviour on `main` is read from its source,
its `README.md` and its `SPEC.md`;
behaviour on a branch is read from the branch's commits,
source and docs,
and every claim in this page names which of the two it rests on.
The scratch folder's kept files hold the commit lists,
branch distances,
added file names and issue search output.

## How the ten branches relate

`fix/git-policy-cli-clean-inside-a-shell-alias-is-measured-where-git-runs-it`
tip `1a6ffedaa0` (2026-11-11) is an ancestor of
`fix/git-policy-cli-discarding-commands-guard-every-file-they-overwrite-or-delete` tip `2f6ac5f6f0` (2026-11-12),
which is an ancestor of
`fix/git-policy-cli-discarding-commands-are-refused-with-an-opt-out-where-they-would-destroy-a-file`
tip `0b67e7ccae` (2026-11-14),
which is an ancestor of `fix/git-policy-cli-discarding-guard-reads-a-command-line-and-a-path-as-git-does`
tip `54733be64c` (2026-11-16),
which is an ancestor of
`fix/git-policy-cli-discarding-guard-refuses-nothing-git-runs-safely-and-a-failed-question-is-never-a-no`
tip `be13e799eb` (2026-11-16).

`fix/git-policy-cli-review-findings-clean-saves-every-nested-repository`
tip `d4e06c4804` (2026-11-12) shares its three commits with that chain
and is also an ancestor of
`fix/git-policy-cli-clean-counts-no-force-as-git-does-and-saves-a-repository-made-while-it-saves`
tip `4b3a9a2925` (2026-11-12).
That last branch adds three commits of its own that no later branch of the guard chain holds:
`cf473b6fc9`,
`68f7340d61` and `4b3a9a2925`.

`fix/git-policy-cli-review-findings-vendored-clone-exemption-keeps-the-save-first-guard`
tip `b4e75f9a5c` (2026-11-12) is an ancestor of
`fix/git-policy-cli-exempt-repository-saves-untracked-files-and-nested-repositories-before-it-discards`
tip `7646eced75` (2026-11-12).

`fix/git-policy-cli-clean-proof-of-a-worktree-reads-the-tree-of-head-from-a-pack`
tip `d953d42ee1` (2026-11-16) stands alone.

The verdicts in this page group the first six branches as one guard chain,
the clean branch as a side chain,
the two exemption branches as one chain,
and the object-reader branch on its own.
Where one chain serves two different outcomes,
each part is judged on its own,
as the 2026-11-11 page does.

## The four kinds

Each piece in this page ends in one of four labels.

- `on-main`:
  `main` does this today,
  in this or another form.
- `overtaken`:
  a recorded decision is against it,
  or a later design replaced it.
- `missing-loss`:
  `main` does not do it,
  and either a real run met the harmful state or work can be lost without it.
- `missing-quiet`:
  `main` does not do it,
  and no recorded real run met a harmful state and no work can be lost without it.

## The discarding guard chain, last round `be13e799eb`

Branches in the chain:
`1a6ffedaa0`,
`2f6ac5f6f0`,
`0b67e7ccae`,
`54733be64c` and `be13e799eb`.
The branch's own reading of the discarding guard is `README.md` and `SPEC.md` at `be13e799eb`,
and its added tests are in the branch's history.

### Parts of the chain that stand on main in another form (`on-main`)

The guard on `main` today
(`package/git-policy/cli/README.md:4919` to `:5134`,
`package/git-policy/cli/SPEC.md:27356` to `:28210`) holds these states that the chain added or fixed,
each brought by another integration round:

- R1 of issue 6383,
  an entry Git did not put there:
  `package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_entries_in_the_way.rs:83`
  to `:197` asks about untracked and ignored entries at the tree and written paths.
  Merged by `66d4fb8765` (2026-12-02),
  recorded in `package/git-policy/cli/doc/the-states-issue-6383-leaves-free-2026-12-02.md`.
- R2 in its byte-reading half,
  an edit behind an index mark:
  `repository_facts_the_marks_the_index_hides.rs:332` to `:370` hashes the worktree bytes with `git hash-object`.
  Merged by `04de0369a3` (2026-12-04),
  recorded in the same page under "What a third later round mended,
  R2 and R6".
- R3,
  a clean whose dry run failed:
  `main` stops on every failed dry run except the one region Git refuses itself,
  `package/git-policy/cli/README.md:4968` to `:4975` and the page's R3 section.
  Merged by `66d4fb8765`.
- R4,
  a bare nested repository found by a clean:
  `package/git-policy/cli/src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/command_clean_nested_repositories.rs:256`
  to `:327` reads `HEAD`,
  `objects` and `refs`.
  Merged by `66d4fb8765`.
- R5,
  a clean below the worktree top:
  `command_clean_nested_repositories.rs:192` to `:215` resolves printed names from the directory the clean runs in,
  and `package/git-policy/cli/README.md:4970` to `:4975` states it.
  Merged by `874f4a832b` (2026-12-04).
- R6,
  a recursive form over a submodule's tracked work:
  `repository_facts_submodules_with_changes.rs` exists and
  `package/git-policy/cli/README.md:5061` to `:5099` states the refusal.
  Merged by `04de0369a3`.
- R7,
  a tree Git reaches by its own guess:
  `repository_facts_the_tree_a_form_writes.rs:144` to `:178` refuses a word
  `git ls-tree` did not list instead of reading `HEAD`'s tree,
  and `package/git-policy/cli/README.md:4998` to `:5012` states it.
  Merged by `874f4a832b`.
- R12,
  a mistyped word under `help.autocorrect`:
  `package/git-policy/cli/README.md:4879` and `binary_autocorrection_tests.rs` exist on `main`;
  the merge `33cf2f3438` (2026-12-04) records it in
  `package/git-policy/cli/doc/main-as-it-stood-after-the-merges-of-2026-12-04-checked-once.md:68`.
- The plain `!git` syntax of a shell alias:
  `main` reads one plain `!git <words>` alias and judges it as the direct spelling is,
  and forwards every other shell alias unguarded,
  `package/git-policy/cli/README.md:5155` to `:5211`,
  from the owner's answer of 2026-12-02
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6910` to `:6928`).
  The alias reading itself landed in `c578ff0c80` and `74e96352d3` (issue 6641,
  2026-11-27 and 2026-12-03),
  `package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/external_git_command.rs:269`.
- Branch 1's shell-alias run directory:
  `main` has `alias_run_directory` in `external_git_command.rs:269`
  and `shell_run_directory` in
  `src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/guarded_forwarded_command.rs:196`.
- Branch 5's save-first fixes for a clean's nested repositories:
  the bare-repository finder,
  the failed-reading stop and the subdirectory name reading are on `main` at the lines named for R3,
  R4 and R5.
  Its bounded look is not:
  see "Safe-only and source-control parts of the guard chain".

Open issue:
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'discarding guard'` returns issue 6383,
"Review and merge the Git wrapper's guard against discarding work (held)",
which names tips `54733be64c` and `be13e799eb` in its body.
The chain's ancestors are contained in those tips.

### Parts of the chain decided against or overtaken (`overtaken`)

- Branch 3 (`2f6ac5f6f0`) saved what a discarding command would overwrite
  (`3b93f9ee02`,
  `129816db2a`).
  The owner's answer of 2026-11-12T10:35:07 replaced that direction:
  `doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
  to `:62` says "Refuse with opt-out (Recommended)" and "This replaces "Ship as built" of 10:27:45.
  The command is refused and names the file;
  `--no-enforce-<rule>` runs it as real Git would,
  with no copy."
- Branch 10's rule that every shell alias is forwarded unguarded
  (`cc5627fc8a`) was narrowed on 2026-12-02:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6914`
  to `:6928` keeps one plain `!git <words>` alias judged,
  which is what `main` does at `package/git-policy/cli/README.md:5169` to `:5211`.
- Branch 2's final refusal of a clean that would delete a nested repository
  (`4b3a9a2925`) was superseded by the owner's answer of 2026-11-15,
  "Delete and log (Recommended)":
  `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:479` to `:482`
  says the clean deletes it as real Git does,
  logs the command and what went,
  and keeps no saved copy.
  Branch 10 carries that answer in `cc5627fc8a`;
  `main` still saves the repository.
  That state is judged under The clean branch's last round,
  `4b3a9a2925`.

### The clean branch's last round, `4b3a9a2925`

Branch `fix/git-policy-cli-clean-counts-no-force-as-git-does-and-saves-a-repository-made-while-it-saves`
contains the three commits of `d4e06c4804` and three own commits.

`4b3a9a2925` itself is `overtaken` by the 2026-11-15 answer at
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:479` to `:482`,
which chose delete and log instead of the refusal this commit builds.
`main` still keeps the saved copy:
`package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/policy_linked_worktree_nested_repositories.rs:222`
to `:238` calls `set_nested_repositories_aside`,
and `package/git-policy/cli/README.md:4968` to `:4969` says the repository is moved whole beside the audit log.

### Clean force count and exclusion patterns, branch 2 (`missing-quiet`)

Two commits of branch 2 stand outside the guard chain and are not on `main`.

- `cf473b6fc9`,
  "count the forces Git acts on,
  where a negated force resets":
  `main` still adds one force for every non-negated occurrence and never resets on `--no-force`,
  `package/git-policy/cli/src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/command_clean.rs:195`
  to `:200` and `:288` to `:293`.
  Without the commit,
  `git clean -f --no-force -f -d -X` is read as two forces where Git acts on one,
  and `git clean -ff --no-force` is read as two forces where Git refuses the clean.
  `main` therefore moves or saves a nested repository for a clean Git keeps or refuses.
  Nothing is lost;
  the action is extra work and a refusal or a saved copy.
  No recorded real run met a state of loss.
- `68f7340d61`,
  "a clean of ignored files is never refused in a linked worktree":
  `main` still refuses a `git clean -X -e <pattern>` when only the pattern calls a path ignored,
  `package/git-policy/cli/README.md:4976` to `:4981`
  and `package/git-policy/cli/SPEC.md:27632` to `:27659`.
  The owner's answer of 2026-11-12T10:27:45,
  `doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:193`
  to `:202`,
  says `git clean -fX` and `-fx` delete,
  exit 0 and are logged,
  with no copy;
  branch 2 reads that as covering the `-e` pattern case.
  `main` refuses a command Git runs,
  so nothing is lost.
  No recorded real run of a person meeting the refusal was found;
  the branch's own control `a_clean_of_ignored_files_with_an_exclusion_deletes_and_is_logged` is the only record.
  Open issue search:
  `gh issue list --repo Aquaticats/Monochromatic --state all --search 'clean exclusion'`
  and `--search 'clean -X'` returned no issue on this.

### Guard gaps that can still lose work (`missing-loss`)

These parts of `be13e799eb` are not on `main`.
Each names the smallest part of the branch that would make its state safe.

#### A written path outside the worktree, through a link, or under a read-tree prefix

What `main` does:
`package/git-policy/cli/src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_discard_written_paths.rs:174`
to `:201` builds a `checkout-index --prefix` path by gluing the prefix text to the name,
without resolving the prefix or judging where it lands;
`command_discard_written_paths_from_the_top.rs:118` to `:154` normalises an absolute word lexically
and never resolves a link component;
`package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_entries_in_the_way.rs:83`
to `:105` asks the written tree's paths only at the top,
ignoring a `read-tree --prefix` directory.

What happens without the branch:
`git checkout-index -f --prefix=../outside/ -a` writes over a person's file outside the worktree,
while the guard asks about a path inside the worktree and finds nothing;
a prefix or destination through a link writes the link's target,
while the guard asks about the link's name;
`git read-tree -u --prefix=out/ <tree>` writes under `out/` while the guard asks about the tree's top-level names.
Work at the outside or prefixed path is replaced or deleted with no refusal and no copy.

Real run:
branch 10's `repository_facts_written_paths_tests.rs:815` to `:818`
records the eighth review's run of `git checkout-index -f --prefix=../outside/ -a`:
Git wrote over a person's file outside the worktree and the reading dropped the path.
The branch's place walk,
`repository_facts_written_paths_place_tests.rs`,
covers outside paths and links,
and its header `repository_facts_written_paths_place_tests.rs:11` to `:25` states the rows.

Decision:
no decision specific to a prefix or a link path was found in `doc/decision`,
`package/git-policy/cli/doc`,
or the package README and SPEC.
The general rule covers it:
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62` refuses a command that would overwrite or delete a file that exists nowhere else,
and `package/git-policy/cli/SPEC.md:101` to `:109` states the same rule.

Open issue:
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'discarding guard'` returns 6383,
which names this branch;
no separate issue names the prefix or link state.

Smallest part that would make the state safe:
the place reading of branch 9's `6667d1cc92` and `53846c692d`
(`WrittenPlace` inside or outside,
a resolved prefix through links,
a link kept as the entry Git replaces),
with the `read-tree --prefix` folder reading of `5cf55e7f36` and the prefix text gluing of `654a6de800`.
On `main` that is a new written-path place reading replacing the lexical `word_below_the_top`
and an outside-path question in `entries_in_the_way`.

#### An edit of the executable bit alone behind an index mark

What `main` does:
`package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_the_marks_the_index_hides.rs:332`
to `:370` compares a symlink's text and a regular file's hashed bytes,
and never compares the file's executable bit against the mode the index holds.
`MarkedEntry` stores `mode` at `:79` to `:90` but `entry_holds_a_different_object` does not read it.
`package/git-policy/cli/README.md:5033` to `:5058` promises only the byte comparison.

What happens without the branch:
`chmod 0755 script.sh` on a file marked `assume-unchanged` leaves `git status` empty,
and `git restore --source=HEAD`,
`git reset --hard`,
`git checkout -f`,
`git read-tree --reset -u`
or `git checkout-index -f` removes the executable bit with no refusal and no copy.
The mode the person chose is data,
as branch 10's `62f98f3e5d` records.

Real run:
branch 10's `binary_discard_difference_axis_tests.rs:5` to `:11` and `:45` to `:48`
and `62f98f3e5d`'s commit message record the tenth review's red control:
the bit was lost in five `assume-unchanged` rows.
No `main` doc line records a run.

Decision:
the general refusal rule,
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62`,
and `package/git-policy/cli/SPEC.md:101` to `:109`.
No decision names the executable bit alone;
branch 10's commit message calls it the person's data.

Open issue:
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'skip-worktree rm'`
returned 6420 and other unrelated issues;
search `'discarding guard'` returns 6383,
which names this branch.
No issue names the executable-bit state separately.

Smallest part that would make the state safe:
branch 9's `62f98f3e5d` and the owner-bit part of `5cf55e7f36`:
keep the index's mode with `MarkedEntry`,
compare the owner's executable bit with the worktree file's
when `core.fileMode` records it,
and ask `core.fileMode` only where the bit differs.

#### A `skip-worktree` edit that `git rm -f --sparse` deletes

What `main` does:
`package/git-policy/cli/src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/rule_worktree_the_marks_the_index_hides.rs:133`
to `:138` gives `Remove` `assume_unchanged: true` and `skip_worktree: false`,
so a removal carrying `--sparse` asks nothing about the edit a `skip-worktree` mark hides.
`package/git-policy/cli/README.md:5056` to `:5058` says only `checkout`,
`restore` and `checkout-index` spellings write a `skip-worktree` entry.

What happens without the branch:
`git rm -f --sparse s.txt` on a tracked file marked `skip-worktree` and edited in the worktree deletes the edit.
`main`'s status query reports the worktree clean because the mark hides the file;
no refusal and no copy stand in the way.

Real run:
branch 9's `3ff600744b` records the third review's defect
and branch 10's `binary_discard_in_the_way_matrix_tests.rs:1687` to `:1727`
drives `git rm -f --sparse s.txt` in the wrapped fixture and asserts the refusal
and the opt-out's deletion.
No `main` record line names a person's run.

Decision:
the general rule at
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62` and `package/git-policy/cli/SPEC.md:101` to `:109`;
no specific decision on `--sparse` was found.

Open issue:
no open issue was found by `--search 'rm --sparse'` or `'skip-worktree rm'`;
`--search 'discarding guard'` returns 6383.

Smallest part that would make the state safe:
branch 7's `3ff600744b`:
read `--sparse` without `--cached` on a removal as reaching the entries the sparse rules hide,
and give `Remove` the `skip_worktree` question beside `assume_unchanged`.

#### A revision whose tree Git resolves differently from the guard's listing

What `main` does:
`package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_the_tree_a_form_writes.rs:104`
to `:118` lists the tree of the literal word with `git ls-tree`,
and `:144` to `:178` rejects a word `ls-tree` did not list.
It does not ask Git the way `checkout`,
`switch` or `restore` resolve a word whose name is both a tag and a branch,
or a range,
and it does not ask `cat-file -t` whether a whole-tree form's word names a commit.
`package/git-policy/cli/README.md:4990` to `:4997` states that
`git checkout -f 'other^{tree}'` and `git reset --hard 'other:'` are refused where Git refuses them.

What happens without the branch:
the guard can read one tree while the command writes another when a name resolves differently for the form;
an ignored or untracked file in the written tree can then be replaced unmeasured.
The false refusal of `other^{tree}` and `other:` loses nothing;
it stops a command Git refuses itself.

Real run:
branch 9's `5cf55e7f36` records the eleventh review's findings,
`54733be64c` records that its own step is "not finished" and that the review's edge script still showed e1,
e2,
e2b,
e3 and e4 to e7 wrong,
and branch 10's `f750716459` records the twelfth review's eighth finding
with a binary control `a_word_git_refuses_as_no_commit_is_left_to_git`.
No `main` record line shows a person's loss from the tree mismatch.

Decision:
the general rule at
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62` and `package/git-policy/cli/SPEC.md:101` to `:109`;
no decision on revision spelling was found.

Open issue:
`--search 'discarding guard'` returns 6383,
which names this branch;
no separate issue names the revision state.

Smallest part that would make the state safe:
branch 9's `5cf55e7f36` and `54733be64c` together with branch 10's `f750716459`:
resolve the word the way the command resolves it (`refs/heads/<name>` first for the forms that prefer the local branch,
`rev-parse --verify`,
ranges by merge base),
list the resolved object's tree with Git's matcher,
and leave a word that names no commit to Git's own refusal for a whole-tree form.

### The clean nested repository's delete and log (`missing-quiet`, owner decided for the branch)

What `main` does:
`main` keeps the nested repository:
`package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/policy_linked_worktree_nested_repositories.rs:222`
to `:238` moves it aside and records `saved-nested-repository`,
and `package/git-policy/cli/README.md:4968` to `:4969` says so.

What happens without the branch:
a person runs `git clean -ffdX` over an ignored nested repository;
`main` moves the repository beside the audit log and lets the clean run.
Nothing is lost;
the repository is kept where the owner's answer decided it should be deleted and logged.
The source code also still preserves saved copies that the owner's rule of 2026-11-12 said the wrapper keeps none of.

Real run:
`doc/planning/cli-git-save-and-go-on-behaviours-and-their-refusals.md:100` to `:109`
records a run of `0.6.1-alpha.15` on `git clean -ffdX` over an ignored nested repository:
real Git deleted the only copy,
and the wrapper moved it beside the audit log.
The run met the state and kept the work.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:479` to `:482`:
"A forced `git clean` that would delete a nested repository:
"Delete and log (Recommended)".
The clean deletes it as real Git does and the wrapper logs the command and what went;
no saved copy."
The recorded decision is for the branch and against `main`'s current save.

Open issue:
issue 6383 is open and its survey names this state R9
(`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6383-table.md:673`
to `:696`).
`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/briefs-written-for-the-states-issue-6383-left-unbuilt-and-the-window-issue-6380-left-report-2026-12-02.txt`
says no brief was written for R9 because the owner answer was older than the code and the owner was being asked.

Smallest part,
for the decision and not because work is lost:
branch 10's `cc5627fc8a` and its `record_what_a_clean_takes` in `policy_linked_worktree_nested_repositories.rs`:
record `nestedRepositories` in one audit line before Git runs,
and remove the `set_nested_repositories_aside` call and the saved-copy notice.

### Safe-only refusals, waits and source controls (`missing-quiet`)

These are parts of `be13e799eb` that `main` lacks.
None loses work,
and no recorded run on `main` met a harmful state.

- Repeated options (issue 6383 state R10):
  `main` reads a force by its first spelling for `rm`,
  `mv` and `checkout-index`
  (`package/git-policy/cli/src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_discard.rs:405`
  to `:412`),
  and `README.md:4984` to `:4989` states that limit.
  So `git rm -f --no-force m.txt` is refused where Git refuses it itself,
  and `git checkout-index -f --prefix=out/ -- a.txt` is refused where Git runs it.
  Branch commits `637e05acd4`,
  `3ff600744b` and `954fedd886` read the last spelling and the separated prefix.
  Nothing is lost;
  a command Git runs or refuses is stopped by the guard.
- A word no option table holds (state R11):
  `main` lets a region its tables cannot read pass to Git unguarded,
  `package/git-policy/cli/SPEC.md:650` states the limit.
  No state is reached today because the tables match Git 2.56.
  Branch 10's `9ad72608c7` and `command_discard_tables_git_tests.rs` add the comparison and refusal.
- A word Git refuses as no commit (state R13):
  `main` refuses `git checkout -f 'other^{tree}'` and `git reset --hard 'other:'`
  where Git refuses them itself,
  `package/git-policy/cli/README.md:4990` to `:4997`.
  Branch 10's `f750716459` leaves them to Git.
- The opt-out over an ignored file (state R14):
  `main` applies the ignored-files transform before reading `--no-enforce-worktree`,
  `package/git-policy/cli/README.md:4861` to `:4869` and `SPEC.md:28196` to `:28201`,
  so `git checkout --no-enforce-worktree tracks` can still be refused by Git.
  Branch 10's `the_opt_out_switches_where_real_git_switches_over_an_ignored_file` fixes it.
- Storage ceilings (state R15):
  `main`'s `<git dir>/index` lookup and the walk of a directory a clean would delete are unbounded,
  `package/git-policy/cli/README.md:5013` to `:5019` and `SPEC.md:28422`.
  Branch 7's `62668d1053` and branch 5's `9e55874364` run them on an awaited thread under
  `WORKTREE_LOOKUP_CEILING` / `READ_CEILING`.
  A stopped mount holds the command;
  no work is lost.
- Source controls (state R16):
  branch 10 adds `source_guard/a_storage_step_of_the_guard_is_bounded_tests.rs` and
  `source_guard/a_query_argument_keeps_its_bytes_tests.rs`.
  `main`'s `source_guard` has neither scan.
  No person meets this state.
- A pathspec file:
  `main` reads no pathspec file for the guard;
  `package/git-policy/cli/README.md:5288` to `:5293` lists a pathspec file and global pathspec modes
  as keeping the rejection without naming a file.
  Branch 9's `cc9eb09d8c` and branch 7's `d5f3080b59` read the file,
  bound the read,
  and hand Git the bytes read.
  `main` stops or refuses such forms;
  nothing is lost.
- Safe forced move into a directory:
  branch 7's `3ff600744b` keeps `git mv -f a.txt b` into a directory allowed,
  while `main`'s written-path reading takes the destination as replaced whole.
  Nothing is lost;
  the safe command is refused.

Open issue for the group:
issue 6383 is open and its survey lists R10,
R11,
R13,
R14,
R15 and R16
(`survey-of-issue-6383-table.md:697` to `:832`);
`briefs-written-for-the-states-issue-6383-left-unbuilt-and-the-window-issue-6380-left-report-2026-12-02.txt`
says those six were written as sentences in README and SPEC and given no brief.
No separate open issue was found for any of them.

## The exempt repository chain, last round `7646eced75`

Branches:
`b4e75f9a5c` (five commits it shares with the branch whose tip is `7646eced75`) and
`7646eced75` (which adds `45bf36625a`,
`71e0f51869` and a style commit).
The branch's own rule is in its `README.md` and `SPEC.md` at `7646eced75`.

### Exempt repository discards without a guard (`missing-loss`)

What `main` does:
`main` exempts a repository below `UV_CACHE_DIR`,
`MISE_DATA_DIR`,
`OUT_DIR`,
or Cargo's build directory from every worktree policy:
`package/git-policy/cli/README.md:5112` to `:5134` says
"a repository a person deliberately keeps under it gets no worktree policies",
and `package/git-policy/cli/SPEC.md:27852` to `:27872` states the same width.
`package/git-policy/cli/src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/effective_target.rs`
builds the list.

What happens without the branch:
a `git reset --hard`,
forced `checkout` or `clean` in such a repository runs as real Git runs it.
A tracked edit or an untracked file there is replaced or deleted with no refusal and no copy;
the only trace is an audit line with outcome `exempt`.

Real run:
`doc/planning/cli-git-discarding-commands-route-findings-on-main.md:667` to `:688`
records a run where `MISE_DATA_DIR` named the repository,
`git reset --hard` exited 0 and the tracked edit was gone,
with only an `exempt` audit line.
`doc/planning/cli-git-save-and-go-on-behaviours-and-their-refusals.md:675` to `:690`
records a run of `0.6.1-alpha.15` with `OUT_DIR` set:
`a.rs` held a person's edit before and the committed text after,
with no copy.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:274` to `:278`,
adopted item 4.5:
"The Cargo build directory:
the exemption is from the linked-worktree rule only;
a discarding command there is refused with an opt-out like anywhere else,
by the rule restated at 10:33."
The general rule is at
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62` and `package/git-policy/cli/SPEC.md:101` to `:109`.
`main` does not do it.

Open issue:
no open issue was found for this state.
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'exempt repository'` returned unrelated issues,
and `--search 'discarding guard'` returned 6383,
whose body names only the two discarding-guard branches.
The branch is named in closed issue 6429,
"git-policy-cli and the Pi driver:
finished work branches of 2026-11-04 to 2026-11-12 are unmerged and no issue names them (held)",
closed 2026-12-03.

Smallest part that would make the state safe:
branch 4's `45bf36625a`,
which replaces the save-first exempt guard of branch 6 (`a80a7b3c13`,
`86fb2f4a92`) with a refusal of what a form would destroy:
the files `policy_linked_worktree_exempt_guard.rs`,
`policy_linked_worktree_exempt_written_paths.rs`,
`policy_linked_worktree_exempt_written_paths_other_forms.rs`,
and `repository_facts_paths_the_form_writes.rs`,
hooked at the allowlisted path in `policy_linked_worktree.rs`.
No copy is kept;
`--no-enforce-worktree` runs the command as Git runs it.
Branch 6's save-first exempt direction is `overtaken` by the same owner answers:
the 2026-11-12 refusal rule at
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:55`
to `:62` and item 4.5 at `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:274` to `:278`.

### A relative `CARGO_BUILD_DIR` masking an absolute Cargo target (`missing-quiet`)

What `main` does:
`package/git-policy/cli/src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/effective_target.rs:432`
to `:443` ends the variable search at the first relative value and returns `None`,
whatever later names hold.
`effective_target_tests.rs:390` to `:405` asserts that a relative `CARGO_BUILD_DIR=build`
with an absolute `CARGO_TARGET_DIR=/target` answers `None`.
`package/git-policy/cli/README.md:5129` and `SPEC.md:27868` to `:27872` say a relative value names nothing.

What happens without branch 6's `7c48023722`:
a build step that exports a relative `CARGO_BUILD_DIR` and an absolute `CARGO_TARGET_DIR`
gets no exemption for its vendored clone,
so a forced checkout there is refused or guarded instead of exempt.
The command is stopped,
so nothing is lost.

Decision:
no decision on a relative `CARGO_BUILD_DIR` was found.
`doc/decision/wrapper-release-and-reviewer-owner-answers-of-2026-11-11.md:136`
to `:143` records the owner's answer "Exempt Cargo build dir (Recommended)"
which reads `CARGO_BUILD_DIR` then `CARGO_TARGET_DIR`;
it does not say what a relative value leaves for a later name.
`main`'s test states the opposite and is a test,
not a recorded owner answer.

Open issue:
`gh issue list --repo Aquaticats/Monochromatic --state all --search 'CARGO_TARGET_DIR'`
returned no issue for this state;
issue 3024 is closed;
open issue 4586 is about uv's macOS cache layout and `effective_target.rs`,
not this variable order.

Smallest part that would make the state safe:
branch 6's `7c48023722`:
mark each variable name by whether Cargo reads it,
skip a relative value under `CARGO_BUILD_DIR` (which Cargo never reads) and keep asking later names,
while a relative value under `CARGO_BUILD_BUILD_DIR` or `CARGO_TARGET_DIR` still ends the search.

## The packed clean proof, branch `d953d42ee1`

Branch `fix/git-policy-cli-clean-proof-of-a-worktree-reads-the-tree-of-head-from-a-pack`
changes the in-process object reader and the cleanliness proof.

### Pack index version 1, a deep delta chain, and verified object names (`missing-loss`)

What `main` does:
- `package/git-policy/cli/src/reading_what_git_saved_on_disk/reading_saved_commits_and_files/reading_a_pack_file.rs:9`
  to `:10` says it returns `None` for a version 1 pack index,
  and `:106` accepts only the version 2 magic.
- `the_entries_of_one_pack.rs:39` to `:40` fixes `DELTA_DEPTH_LIMIT` at 100,
  and `:86` returns `None` beyond it.
- `the_object_database.rs:518` to `:554` reads a pack entry or a loose object
  without hashing its bytes against the name asked for.
- `the_object_database.rs:397` to `:406` answers `Option`,
  with no store-specific reason;
  `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_state.rs:510`
  to `:529` returns only "the object database has a layout the reader does not know"
  and "the tree of HEAD is unreadable".

What happens without the branch:
a repository whose pack index is version 1
(`git -c pack.indexVersion=1 repack -a -d -f`),
or whose tree of `HEAD` lies past a hundred deltas
(`git gc --aggressive`,
which repacks at depth 250),
makes the cleanliness proof decline the store.
A worktree removal that rests on that proof refuses or falls back to Git,
and the person meets a generic unreadable-store sentence instead of one naming the store and its fix.
A pack or loose object whose bytes do not hash to the name asked for is trusted as that object,
so a corrupt or lying store can prove a tree nobody asked for.
The declined store itself loses nothing because the caller asks Git or refuses;
the unverified name can lose work in a removal that trusts a wrong tree,
and no recorded run met that corruption.

Real run:
branch 8's commit `fe3354d5fe` records two red rows:
`a_tree_of_head_in_a_pack_with_a_version_one_index_is_read`
and `a_tree_of_head_at_the_end_of_a_delta_chain_deeper_than_a_hundred_is_read`,
and its message says the second row's words are the words a review met in a packed fixture:
`git repack -f --depth=250`,
a tree below `HEAD` at the end of a chain of 125 deltas,
with the reader giving up past a hundred.
`cdc321ed71` records the run and the fix:
both pack index versions and a delta chain as deep as the pack holds.
No document on `main` records the refusal.

Decision:
search of `doc/decision` and `package/git-policy/cli/doc` for `pack index`,
`delta chain`,
`version 1`,
`gc --aggressive` and `object reader` found no decision on these store forms;
the object-reader decision on file is only about a named replacement base,
`doc/decision/cli-git-object-reader-named-replacement-base-is-a-recorded-limit.md:1` to `:16`,
and does not decide pack indexes or delta depth.

Open issue:
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'pack index version 1'`,
`--search 'delta chain deeper'`,
`--search 'pack.indexVersion'`,
`--search 'object reader'` and `--search 'clean proof'` returned no issue for these forms.
The branch is not named in closed issue 6429,
which covers 2026-11-04 to 2026-11-12.

Smallest part that would make the state safe:
branch 8's `cdc321ed71`:
read version 1 and version 2 pack indexes,
follow a delta chain bounded by the pack's own entry count rather than a fixed 100,
hash every decoded object against the name asked for before returning it,
and answer the store's refusal reason in words.
The iterative delta walk with a zero-distance loop check and step counter is `be08aac8b8`;
it is the cheaper shape of the same read and not needed for the two red rows if recursion stays bounded by
the pack entry count.

## What was searched and not found

- No open issue was found for the exempt repository state,
  the relative `CARGO_BUILD_DIR`,
  the clean exclusion-pattern refusal,
  or the packed store forms.
  Searches run were `gh issue list --repo Aquaticats/Monochromatic --state open --search <words>`
  for `discarding guard`,
  `discarding guard`,
  `clean exclusion`,
  `clean -X`,
  `exempt repository`,
  `vendored clone`,
  `CARGO_TARGET_DIR`,
  `OUT_DIR`,
  `MISE_DATA_DIR`,
  `pack index version 1`,
  `delta chain deeper`,
  `pack.indexVersion`,
  `object reader`,
  `clean proof`,
  `rm --sparse` and `skip-worktree rm`.
  Closed issue 6429 names several of the branches and closed issue 6383's relative entry is the discarding guard;
  issue 6383 is open and names only the two last discarding-guard branches.
- No recorded decision was found on:
  a written path outside the worktree or through a link,
  a `read-tree --prefix` folder,
  the executable bit alone behind an index mark,
  `git rm -f --sparse` over a `skip-worktree` edit,
  revision spelling differences,
  a relative `CARGO_BUILD_DIR`,
  or pack index version 1 and delta depth.
  The general owner rule of 2026-11-12 and the package's "What never discarding a person's data means"
  cover each refusal case by its words,
  and the object-reader decision on file covers only the named replacement base.

## What this reading could not settle

- Nothing was built or run,
  so every statement about `main`'s behaviour rests on its source,
  README and SPEC,
  and every statement about a branch rests on the branch's commits and files.
- Branch 9's `54733be64c` says in its own message that its revision step is "not finished",
  and that the review's edge script still showed e1,
  e2,
  e2b,
  e3 and e4 to e7 wrong;
  branch 10's `f750716459` fixes one further finding.
  Which revision spellings still diverge on `be13e799eb` was not measured.
- Whether the 2026-11-12 answer "Keep allow and log" was meant to cover a path only a
  `clean -X -e` pattern calls ignored is not settled by a later record;
  branch 2 reads it that way and `main` refuses that path.
- Issue 6383's survey of 2026-12-02 says state R9 waits for the owner while the 2026-11-15 answer
  already says delete and log;
  no later record settles why `main` still saves the nested repository.
- Some branch 10 fixes may have been ported in part under other names in later December rounds;
  the behaviour checks in this page name the files and lines on `main` where each was looked for,
  and a test run could find a narrower difference than the file reading does.
