# The policy-bound version files wait for the policy folder to split

Unapproved and non-final.
A round measured the move the layout plan asks for at step 5 and found it adds
five `rust/folder-uses-links` findings that no allow-list line may record,
so it built nothing and names here what closes the move.
The owner declares completion.

## What the plan asks

`doc/planning/cli-git-source-layout-target-tree.md`,
"Changes so that a library stands alone",
lines 6580 to 6583:

- "Policy-bound version files stay out.
  `dependent_version_lifecycle`,
  `dependent_version_policy` and `policy_dependent_version` are program files;
  the eleven others take no program type."

The same page,
"dependent-version-bump-check",
lines 1779 to 1783,
sends them to the program folder `checking_version_bumps_in_a_commit`,
and line 1403 says the library "loses three policy-bound files".

`doc/planning/cli-git-source-layout-target-tree-files.md`,
lines 768 to 778,
gives that folder four files,
of which three are the three above and the fourth is `policy_dependent_version_commit.rs`,
whose source is `src/native/dependent_version/policy_dependent_version_commit.rs`.

The move order is the same page's step 5,
`doc/planning/cli-git-source-layout-target-tree.md`,
lines 6974 and 6975:
"The seven changes of "Changes so that a library stands alone",
one commit each."
Each change there holds only if the crate keeps building and its tests keep passing.

## The state on main

Read at `00ff17de6c` (2026-12-07T06:39:41-05:00),
all paths under `package/git-policy/cli/src/native/`.

The three files of the plan's bullet,
and the fourth of the file tree,
read the program's own types:

- `dependent_version/dependent_version_lifecycle.rs` lines 28 to 55:
  `candidate_error`,
  `candidate_object`,
  `candidate_record`,
  `candidate_store`,
  `candidate_version` and `direct_fix_install`,
  beside `dependent_version_content` of its own folder.
- `dependent_version/dependent_version_policy.rs` line 54:
  `use crate::policy_trigger::Trigger;`.
- `dependent_version/policy_dependent_version.rs` lines 42 to 103:
  `candidate_version`,
  `dependent_version_content`,
  `dependent_version_lifecycle`,
  `dependent_version_policy`,
  `diagnostics`,
  `policy_content`,
  `policy_dependent_version_commit`,
  `policy_dependent_version_outcomes`,
  `policy_engine`,
  `policy_trigger`,
  `repository_facts`,
  `repository_location` and `worktree_identity`.
- `dependent_version/policy_dependent_version_commit.rs` lines 26 to 65:
  `candidate_object`,
  `candidate_version`,
  `event_path`,
  `policy_added_path`,
  `policy_content`,
  `policy_engine`,
  `repository_facts` and `repository_location`,
  beside `dependent_version_content`,
  `dependent_version_lifecycle` and `dependent_version_policy` of its own folder.

The version-bump library is the fourteen files the file tree gives it,
`doc/planning/cli-git-source-layout-target-tree-files.md` lines 60 to 85:
`dependent_version_plan`,
`dependent_version_bundled`,
`dependent_version_graph`,
`dependent_version_imports`,
`dependent_version_publishable`,
`dependent_version_states`,
`dependent_version_paths`,
`dependent_version_text`,
`dependent_version_manifest`,
`dependent_version_content`,
`dependent_version_release`,
`dependent_version_yaml`,
`dependent_version_yaml_lines` and `dependent_version_yaml_lines_scalar`.
A search for `crate::` over those fourteen files at the base names only modules of their own folder,
and none of them writes `super::`,
so the second half of the plan's bullet holds on `main` already.
The folder `dependent_version/` holds more than those fourteen:
`policy_added_path.rs` and `policy_dependent_version_outcomes.rs` are program files too,
and the six test-only modules are the library's own controls.

## What the move measured

Both measurements ran `mise run //package/git-policy/cli:lint:monochromatic-lint` on `main`'s base
and once with the move applied,
and both compared the `rust/folder-uses-links` findings by file,
line and text.

The base prints 38 of them,
which are the 38 `doc/handover/cli-git-rust-implementation.md` lists under "The layout findings `main` prints,
which no line records".
Two more textual mentions of the rule's name in that log are Markdown
diagnostics of `package/git-policy/cli/README.md` and `SPEC.md`,
not findings.

### The four-file move

With the three files and their sidecars moved,
`policy_dependent_version_commit.rs` moved with them,
the new folder's `uses/` links written for `candidate`,
`dependent_version`,
`policy`,
`repo_read` and `worktree`,
and every `crate::` path that named a moved module rewritten,
the lint prints 46 findings:
8 new and none removed.
Five of the eight are the finding kind no line may record,
and neither `policy/uses/` nor `dependent_version/uses/` existed,
so `policy` and `dependent_version` each reported a `missing-link` to the new folder.
Two allow-list lines whose use the move removed reported themselves dead:
`uses src/native/policy -> src/native/dependent_version` (line 833) and
`missing-link src/native/policy -> src/native/dependent_version` (line 337).

### The expanded move

A second measurement also moved `policy_dependent_version_outcomes.rs`,
which is the one production file left in `dependent_version/` that names the moved modules,
wrote both `uses/` links and deleted the two dead lines.
It prints 45 findings:
7 new and none removed,
of which two are removable,
a link that no code used and the second dead line,
which leaves five.

Those five are the cost of the move:

- one loop between two folders,
  "These folders use each other in a loop":
  `checking_version_bumps_in_a_commit` uses `policy`
  (`dependent_version_lifecycle.rs` line 55,
  `crate::direct_fix_install::InstallChange`),
  and `policy` uses `checking_version_bumps_in_a_commit`
  (`policy/policy_checks.rs` line 59,
  `crate::checking_version_bumps_in_a_commit::policy_dependent_version::DependentCheck`);
- four uses that join a loop the allow list already tolerates,
  each with no line to record it:
  the new folder uses `candidate`,
  `dependent_version`,
  `repo_read` and `worktree`,
  and each of those folders sits in a tolerated loop with `policy`
  or with `dependent_version`,
  so the new folder's entry into the circle is a finding of its own.

The five are derived from that run rather than printed by one:
the run held the two removable findings above,
and nothing measured a third state without them.

## Why no line can record them

The loop finding is a plain `uses` finding,
which needs a line the list does not hold,
and `checking_version_bumps_in_a_commit` appears in no line of `layout-allow-list/folder-rule.txt`.

The four others are the kind the linter refuses to key at all:
`package/linter/monochromatic-lint/src/layout_folder_links_tolerated_uses.rs`,
`use_joining_a_tolerated_loop` at line 145,
writes `key: String::new()` at line 171,
and its own doc says the finding "carries no key,
so no round can record a new loop edge;
the loop is untangled first,
or the use is removed."

`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md` holds the rule at line 20:
"The loops and mutual uses that exist today go on an allow-list that may only shrink,".
Its section "Wiring uses merge with their findings unrecorded" is the one
owner answer that lets a new use reach `main` unrecorded,
and it covers the wiring of a built piece into the command that reaches it,
with the coordinating session's reading written beside it:
"the answer covers the wiring of a built piece into the command that reaches it,
and any other new use inside a tolerated loop is still a finding to remove
before its branch merges."
A planned relocation of four program files is not that wiring,
and one of the five is not even a use inside a tolerated loop but a new loop.

## Why no other placement avoids it

The check must read the engine's interfaces,
and today they stand in folder `policy/`:
`policy_content.rs`,
`policy_engine.rs`,
`policy_trigger.rs`,
`diagnostics.rs`,
`event_path.rs`,
`policy_events.rs` and `direct_fix_install.rs` are files of that folder,
so any folder that holds the check uses `policy`.
The registry of shipped checks,
`policy/policy_checks.rs`,
must name the check,
so `policy` reaches the check by some path whatever folder holds it.
A folder cycle therefore stands for every placement in this crate,
not only for the folder the plan names.

The plan's own tree dissolves it,
and only at step 7:
`doc/planning/cli-git-source-layout-target-tree-files.md` line 3032 moves
`src/native/policy/policy_checks.rs` into this folder:
`the_list_of_checks_every_commit_runs/`,
as its file `the_list_of_shipped_checks.rs`,
line 2427 and its neighbours move the engine's interfaces to `running_policies_and_settling_their_corrections/`,
the list folder's `uses/` row at line 3029 names `checking_version_bumps_in_a_commit`,
and the check folder's `uses/` row at line 770 names
`running_policies_and_settling_their_corrections` and not the list folder.
That is one direction each way once the two live apart,
and one loop while one folder holds both.

## What closes it

Three ways,
none of them this round's.
The split this page ranks first was measured on 2026-12-07 and did not land either:
[`cli-git-source-layout-step-7-the-policy-folder-split-grows-the-allow-list.md`](cli-git-source-layout-step-7-the-policy-folder-split-grows-the-allow-list.md)
holds that measurement.
Note of 2026-12-07T23:10:58-05:00:
it landed later that day,
in the merge `d451a78a36` of 2026-12-07T22:59:10-05:00,
after the project decided what the layout allow list takes when a folder is split.

Reordering the move order.
Pros:
it is the plan's own answer,
the loop disappears when `policy/` is split,
and the lint stays as `main` has it.
Cons:
step 7's group folder `running_every_check_in_order` must exist first,
which is a larger commit than this move,
and this round's brief forbids touching that folder.
Cost:
one step-7 commit for the policy folder,
before this move.

An owner's answer that this relocation may merge with its five findings.
Pros:
the four files leave the library now,
and the findings are named on `main` rather than hidden.
Cons:
it amends "may only shrink",
and the wiring precedent does not cover it.
Cost:
`main` prints five more findings until step 7 untangles them,
and the handover's list grows by five.

Recording new findings in the list.
Pros:
the list becomes a truthful account.
Cons:
it amends the owner's decision and needs a linter release,
which this round may not make.
Cost:
a linter change and a release before any round can use it.

Ranking:
reordering > an owner's answer > recording.
Reordering removes the state rather than accepting it,
an owner's answer leaves a red `main` whose cost step 7 already pays,
and recording changes the tool every other round runs.

## What this round ran, and what it did not

The crate's check ran on a rented machine at the base and ended 0.
The whole library's tests ran there once:
12514 tests run,
12514 passed,
61 skipped.
The layout lint ran on this workstation at the base,
exit 1,
38 `rust/folder-uses-links` findings.
Both move measurements ran the same lint and were reverted;
the tree this page is committed from holds `main`'s Rust unchanged,
so no second test run is owed.

## Corrections this round owes

The brief's line numbers are older than the files they name.
At the base,
"Policy-bound version files stay out" stands at `doc/planning/cli-git-source-layout-target-tree.md` lines 6580 to 6583,
not 6571 to 6574;
the library's bullet stands at lines 1779 to 1783 and its "Depends on:
nothing."
at 1788 and 1789,
not 1775 to 1781 and 1782 to 1783;
step 5 stands at lines 6974 and 6975,
not 6966 and 6967;
the "Next" note's words "the version files or the test helpers' split" stand at lines 8255 and 8256,
not 8239 to 8244;
and "A new sibling file there is one more such finding" stands at lines 8064 to 8066,
not 8050 to 8052.

The plan counts eleven files beside the three that leave,
which was the folder on 2026-11-07;
the plan's own file tree gives the library fourteen,
so the bullet's count is older than its tree.

The plan names three files that leave,
and its file tree moves four;
`policy_dependent_version_commit.rs` reads program types as the three do,
so the plan's sentence was written before that file existed.

Neither the bullet nor the file tree places `policy_dependent_version_outcomes.rs`,
which reads `LifecycleWorkspace`,
`DependentFinding` and the engine's interfaces,
and which the move can leave in `dependent_version/` only at the price of a second loop.
A later amendment of the plan owes that file a destination.

The brief asks two things of the allow list that cannot both hold:
one step requires every line whose use the change removed to be deleted,
and "What this round must not touch" forbids touching any line of `layout-allow-list/folder-rule.txt`.
No line was touched,
because no move landed.

## The coordinating session's answers of 2026-12-07T07:43:17-05:00 (veto open)

Unapproved and non-final.
The session took these under the owner's instruction for this session to take non-destructive choices the owner would
likely pick.

- Question 1,
  whether the relocation may merge with its five findings or waits:
  it waits for step 7's split of `policy/`,
  the order this page ranks first,
  because waiting removes the state and adds or deletes nothing.
  The owner's "Merge red,
  untangle later" does not reach it:
  `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md` gives that answer to a round that wires a built
  piece of the ZFS route into a command,
  and a later record reads the owner's words no wider than they were.
- Question 3,
  which instruction wins when a round's brief says both to delete every allow-list line a change empties and to touch no
  line of `layout-allow-list/folder-rule.txt`:
  the same decision lets the allow list only shrink,
  so a round deletes the lines its change empties and adds none.
- Question 2,
  where `policy_added_path.rs` and `policy_dependent_version_outcomes.rs` go:
  open,
  for the design of step 7's split,
  which places them with the rest of `policy/`.
