# One tool writes the uses links the folder rule names, and refuses the rest

Unapproved and non-final:
the owner declares completion.
What is here was done and checked by the round named in the last section,
and what is open stands at the end.

The record's rule is that a folder's `uses` links are written when that folder's uses no longer loop,
and that the allow-list lines of those links are deleted in the same change
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
Until this round a person held it:
the linter printed the link command in each finding's help,
and the person typed the command and deleted the line by hand.
This round gives the rule one owner in the package's `bin` folder,
a tool that reads the allow list,
writes the links the record allows,
deletes their lines in the same change,
and prints one line per entry saying what it did and which line of the list decided it.

## The state the round found, by the command that read it

All of these were measured in the worktree at `ef0e3aed6d`,
which is the `main` the worktree was made from,
and the merge of `origin/main` partway through the round moved every one of them;
the numbers after that merge stand under the heading "The merge that moved the numbers".

The counts of the folder rule's list,
by the first word of each line:

```sh
# run in package/git-policy/cli
cut --delimiter=' ' --fields=1 layout-allow-list/folder-rule.txt | sort | uniq --count
```

```text
      7 #
      3 glob
     62 group-file
      3 link
    335 missing-link
     34 names-group
     17 summary-missing
      1 unused-link
    490 uses
```

That is 945 data lines,
which is the 490 uses plus the 455 entries of the other kinds.
The brief's count of 945 entries and of each kind matched the tree exactly.

The 322 pairs a `uses` line refuses,
the six that name the crate root,
the five that name the folded kernel gate,
and the 17 summary lines,
by a script that reads the same file
(`keep/step-1-allow-list-readings.log`,
whose `python3` source stands beside it in the scratch folder):

```text
missing-link refused by a uses line 322
missing-link refused for an ancestor 6
  ancestor line 160: src/native/kept_references -> src/native
  ancestor line 165: src/native/landing -> src/native
  ancestor line 257: src/native/push -> src/native
  ancestor line 274: src/native/repair -> src/native
  ancestor line 298: src/native/service -> src/native
  ancestor line 342: src/native/worktree -> src/native
missing-link left to write 7
  write line 144: src/native/health/sanoid_coverage -> src/native/health/doctor_zfs_route
  write line 327: src/native/start_probe -> src/native/zfs_compatibility_gate
  write line 380: src/native/worktree_clone_add_route -> src/native/zfs_compatibility_gate
  write line 382: src/native/worktree_clone_link_repair -> src/native/zfs_compatibility_gate
  write line 391: src/native/worktree_clone_removal_proof_and_plan -> src/native/worktree_clone_snapshot_batch
  write line 393: src/native/worktree_clone_removal_proof_and_plan -> src/native/zfs_compatibility_gate
  write line 409: src/native/worktree_copying -> src/native/zfs_compatibility_gate
missing-link naming src/native exactly: 6
missing-link naming zfs_compatibility_gate: 5
summary-missing refused for a group on either side of a uses line 17
summary-missing left to write 0
groups named by summary-missing: ['src/native/health', 'src/native/invocation']
```

The two counts of the tree,
and the line of the linter the tool copies the link's shape from
(`keep/step-1-tree-readings.log`):

```sh
ls -d package/git-policy/cli/src/native/*/uses | wc --lines   # 31
grep -n 'pub fn link_command' package/linter/monochromatic-lint/src/layout_link_entries.rs   # 122
find package/git-policy/cli/src -type l | wc --lines   # 167
```

No program of the package wrote a `uses` link before this round:
`rg -l 'uses/' package/git-policy/cli/bin` listed eight files,
and the only ones that touch a link's own path are the mover's
(`native-source-folder-move.ts`,
`native-source-folder-placement.ts`),
which renames the links of a folder it moves and writes no link a finding names.

Two readings answer differently from what the brief says,
and both were checked rather than assumed:

- The `uses` lines of the list are the linter's own answer to which folders loop,
  not only the pairs inside them.
  The graph of the 490 `uses` lines holds one loop of 51 folders,
  and of the 13 pairs no line names,
  none has both ends in one loop
  (`keep/step-1-allow-list-readings.log`,
  its two `python3` sections).
  So a test on the loop as well as on the pair refuses nothing more than the pair test does today,
  and it is the test the record states,
  so the tool applies both.
- The round's `src/native/zfs_compatibility_gate` is the folder the brief says another round renames to
  `the_zfs_kernel_gate`.
  Its five `missing-link` lines are the ones that wait for that round.

## The controls, red before the tool and green after

The unit test file is `package/git-policy/cli/bin/native-write-uses-links.unit.test.ts`.
Each control builds a crate of its own under a folder the test makes with `mkdtempDisposable`
under `~/temp/agent` (`AGENTS.md`,
rule `THR`),
so no control touches `package/git-policy/cli/src/` and no two share a folder.
The fixture crate the first control builds is named `native-write-uses-links-<six random characters>`
under `~/temp/agent`,
and its own folders are
`src/native/alpha`,
`src/native/beta`,
`src/native/household`,
`layout-allow-list/folder-rule.txt` and,
where a control
needs one,
a `uses` folder holding a link that already stands.

The file was committed first with a skeleton tool,
and the whole file failed with eleven FAIL lines,
one per control,
each an assertion failure of its own and never a build that did not compile
(`keep/unit-test-red-before-the-tool-exists.log`):

```text
[a mutually using pair is refused, and its line and its tree are left as they stand] [FAIL] (15ms)
[a target that is an ancestor of its folder is refused] [FAIL] (7.9ms)
[a use inside no loop has its link written and its line deleted] [FAIL] (15ms)
[a tree with no group folder reads no summary line and says so] [FAIL] (16ms)
[a line the tool cannot read refuses the whole list] [FAIL] (17ms)
[a dry run over a tree with no group folder writes nothing and exits 0] [FAIL] (18ms)
[a summary line whose group sits on one side of a uses line is refused] [FAIL] (18ms)
[a group folder has its summary link written] [FAIL] (18ms)
[a pair whose folders sit in one loop is refused even when no line names the pair] [FAIL] (18ms)
[an entry that already stands as a link elsewhere is a fault, and the old link is untouched] [FAIL] (20ms)
[a dry run writes nothing, deletes nothing and exits 0] [FAIL] (21ms)
[FAIL] (23ms) AggregateError: 11 children failed in suite "(root)"
```

The tool's first whole run of the file passed all eleven
(`keep/unit-test-2-all-eleven-controls-pass.log`),
a second run after two controls' wordings were corrected passed all eleven
(`keep/unit-test-3-after-the-split-into-four-modules.log`),
and the last run of the file after the review's findings passed all fifteen
(`keep/unit-test-6-fifteen-controls-final-shape.log`).
The whole package run that holds the file is green with every control named
(`keep/step-6-test-unit-whole-package-third-run.log`):

```text
[info] [writeUsesLinks] [PASS] a mutually using pair is refused, and its line and its tree are left as they stand,
a target that is an ancestor of its folder is refused, a pair whose folders sit in one loop is refused even when no
line names the pair, a summary line whose group sits on one side of a uses line is refused, a use inside no loop has
its link written and its line deleted, a group folder has its summary link written, an entry that already stands as a
link elsewhere is a fault, and the old link is untouched, a tree with no group folder reads no summary line and says
so, a line the tool cannot read refuses the whole list, an entry whose link already stands as this entry wants it has
its line closed, and no second link is made, a summary line naming a folder that is no group is refused, while the
tree holds a group, a folder standing where a link must go is a fault, and the folder is untouched, a target inside a
group is written as the path from its own uses folder, and the whole list but that line is kept, a dry run writes
nothing, deletes nothing and exits 0, a dry run over a tree with no group folder writes nothing and exits 0 (55ms)
```

The controls the brief asks for,
and the shape each one holds:

1. A mutually using pair with its `uses` line and a `missing-link` line:
   refused,
   the `uses` folder is not made,
   and every line of the list stands where it stood.
2. A use inside no loop:
   its link is written and its line deleted,
   and the entry reads back as a link whose target is `../../delta`,
   the folder the line names.
3. A `missing-link` whose target is an ancestor of its source folder:
   refused,
   and no `uses` folder is made.
4. A `missing-link` whose entry name is already a link pointing elsewhere:
   a fault,
   exit status 1,
   the old link untouched
   and its line kept.
5. A group folder with a `summary-missing` line:
   the link `src/native/household/uses/neighbour` is written.
6. A tree with no group folder:
   no `summary-missing` line is read,
   the run prints the sentence that says why,
   writes nothing,
   and exits 0.
7. A dry run over the controls' own shapes:
   nothing is written,
   nothing is deleted,
   the list's text is compared before
   and after,
   and the run exits 0.

Four more controls hold what a review of the tool found:
the entry whose link already stands as that entry wants it (the line is closed and no second link is made),
a `summary-missing` line whose group is a folder the tree does not hold as a group while the tree holds one,
a folder standing where a link must go,
and a target inside a group
written as the path from its own `uses` folder with every other line of the list kept.

## What the tool is, and what it does not touch

Four modules under `package/git-policy/cli/bin/`,
and the command is the fourth:

- `native-write-uses-links.ts` is the command.
  It reads the list,
  asks for one answer per entry,
  writes the links the
  record allows,
  deletes those lines,
  and prints the report.
  A dry run is the default and `--write` acts.
- `native-folder-rule-line.ts` answers what a line of the list says:
  the `uses` lines,
  the `missing-link` lines,
  the `summary-missing` lines,
  and the shape each takes.
- `native-folder-rule-tree.ts` answers what the tree holds:
  what stands at a link's path,
  which folders are groups,
  which folders sit in one loop of the recorded uses,
  and the link one owed line asks for.
- `native-link-answers.ts` answers one entry:
  the link the record allows,
  the refusal the record decides,
  or the fault
  the tree makes.

A line of the report is one entry,
in the order the list holds it:

```text
line 327: would write src/native/start_probe/uses/zfs_compatibility_gate -> ../../zfs_compatibility_gate, and delete the line
line 76: REFUSED missing-link src/native/account_companion -> src/native/foundation, decided by line 463: the list holds uses src/native/account_companion -> src/native/foundation, a use inside a loop it tolerates
line 1: FAULT missing-link src/native/iota -> src/native/kappa, src/native/iota/uses/kappa already stands as a link to ../../lambda
totals: entries read: 968, this tool's: 346, writes: 20, refusals: 326, faults: 0
```

The link it makes is the one the linter's own help prints
(`layout_link_entries.rs:122`,
`link_command`):
`<folder>/uses/<the target's name>`,
holding a path relative to the `uses` folder,
so the link the tool writes is the link the linter then reads as the one its finding wanted.
The list is written to a file beside it and renamed into place,
because the allow list is a file rounds write at the same time,
and the tool never adds a line:
it deletes the lines whose links it wrote and leaves every other byte of the file.

## The rule it applies, and each refusal shape word for word

A `missing-link X -> Y` line is written only when
the list holds no `uses X -> Y` line,
the two folders do not sit in one loop the `uses` lines tolerate,
and Y is neither X nor an ancestor of X.
A `summary-missing G E` line is written only when G is a group folder of the tree
and no `uses` line names G on either side.

The refusal shapes,
each quoted from the run over this crate
(`keep/step-5-dry-run-over-the-crate-third-run.log`) with the folder names replaced by the folders of the record:

```text
line 4: REFUSED missing-link src/native/alpha -> src/native/beta, decided by line 2: the list holds uses src/native/alpha -> src/native/beta, a use inside a loop it tolerates
line 1: REFUSED missing-link src/native/team/one -> src/native/team, decided by line 1: src/native/team is an ancestor of src/native/team/one, so the link would point up its own tree
line 4: REFUSED missing-link src/native/chain_one -> src/native/chain_three, decided by line 1: src/native/chain_one and src/native/chain_three sit in one loop, and none of the uses lines 1, 2, 3 names the pair
line 2: REFUSED summary-missing src/native/household src/native/neighbour, decided by line 1: the list holds uses src/native/neighbour -> src/native/household, so the group src/native/household sits on one side of a loop it tolerates
line 1: REFUSED summary-missing src/native/plain src/native/neighbour, decided by line 1: src/native/plain is not a group folder of this tree, so its summary link is not this tool's to write
line 8: REFUSED missing-link src/native/lambda -> src/native/lambda, decided by line 8: src/native/lambda is the folder itself, so a link would point at the folder it sits in
line 1: FAULT missing-link src/native/iota -> src/native/kappa, src/native/iota/uses/kappa already stands as a link to ../../lambda
line 1: FAULT missing-link src/native/xi -> src/native/omicron, src/native/xi/uses/omicron already stands, and it is not a link
```

The first four of those are the sentences the controls pin,
word for word,
in the unit test file.
The exit status is 0 when every entry was written or refused,
and non-zero when a run that writes meets a fault,
or when the list or a line of a shape the tool acts on cannot be
read;
a dry run always answers 0,
because it changed nothing.

## The dry run over this crate

The command,
from `package/git-policy/cli`,
with the provider variables unset because the tool makes no call to a provider
and a `mise` task is not what runs it:

```sh
env --unset=OVH_ENDPOINT --unset=OVH_APPLICATION_KEY --unset=OVH_APPLICATION_SECRET \
  --unset=OVH_CONSUMER_KEY --unset=MVM_OVH_PROJECT_ID node bin/native-write-uses-links.ts
```

The run at the commit the worktree was made from,
before the merge (`keep/step-5-dry-run-over-the-crate.log`),
read 945 entries,
answered 352 of them,
and would write seven,
exactly the seven the brief names:

```text
totals: entries read: 945, this tool's: 352, writes: 7, refusals: 345, faults: 0
      6 src/native is an ancestor of X so the link would point up its own tree
    322 the list holds uses X a use inside a loop it tolerates
     17 the list holds uses X so the group X sits on one side of a loop it tolerates
```

Those seven,
each left to the round that applies the tool:

- `src/native/start_probe -> src/native/zfs_compatibility_gate`,
  line 327,
- `src/native/worktree_clone_add_route -> src/native/zfs_compatibility_gate`,
  line 380,
- `src/native/worktree_clone_link_repair -> src/native/zfs_compatibility_gate`,
  line 382,
- `src/native/worktree_clone_removal_proof_and_plan -> src/native/zfs_compatibility_gate`,
  line 393,
  and `src/native/worktree_copying -> src/native/zfs_compatibility_gate`,
  line 409,
  wait for the round that renames that folder to `the_zfs_kernel_gate`,
  because a link made to a folder name that round changes would be a link to repair;
- `src/native/health/sanoid_coverage -> src/native/health/doctor_zfs_route`,
  line 144,
  and `src/native/worktree_clone_removal_proof_and_plan -> src/native/worktree_clone_snapshot_batch`,
  line 391,
  wait for the round that writes real links,
  because this round writes none:
  writing one here would put this
  round's commit in the path of the rounds writing the allow list today.

No link was written on this branch and `layout-allow-list/` was not changed.

## The merge that moved the numbers

`origin/main` moved while this round ran,
and the merge brought
the policy folder's split into `safe_file_saving` and `understanding_the_git_command_you_typed`
(`d451a78a36`) and a fix to the fuzz package's planted entries (`b3d06ae037`).
Every number of the list moved with it,
so the ones above are quoted beside the log that read them
and the run after the merge is here (`keep/step-5-dry-run-over-the-crate-after-the-merge.log`):

```sh
cut --delimiter=' ' --fields=1 layout-allow-list/folder-rule.txt | sort | uniq --count
```

```text
      7 #
      3 glob
     62 group-file
      3 link
    329 missing-link
     35 names-group
     17 summary-missing
      1 unused-link
    518 uses
```

```text
totals: entries read: 968, this tool's: 346, writes: 20, refusals: 326, faults: 0
      6 src/native is an ancestor of X so the link would point up its own tree
    303 the list holds uses X a use inside a loop it tolerates
     17 the list holds uses X so the group X sits on one side of a loop it tolerates
```

`ls -d src/native/*/uses | wc --lines` answered 33 and `find src -type l | wc --lines` answered 240 after the merge.
Thirteen more entries became writable,
all of them for `saving_files_so_a_crash_leaves_no_half_file`
and `the_words_meant_for_this_wrapper`,
which the merge moved out of the loop the old list tolerated.
The rule did not change;
the tree did.

## The checks, each in its own capped scope, and its exit status

Each ran as `systemd-run --user --scope --slice=agent-work.slice` with its own memory,
CPU,
task and IO caps,
from `package/git-policy/cli` unless the line says otherwise.

- `mise run //package/git-policy/cli:lint:types` (5000M,
  800%,
  1024 tasks):
  exit 0 (`keep/step-6-lint-types-fifth-run.log`).
  Its output holds no `error TS` line.
  The task prints no count of the files it checked:
  its own words say so,
  and this round read that line rather than a
  count.
  Two earlier runs of it exited 1:
  the first on two `Expected 1 arguments, but got 2` lines of this round's own
  error class (`keep/step-6-lint-types.log`),
  the second after the module split
  (`keep/step-6-lint-types-third-run.log`).
- `mise run //package/git-policy/cli:lint:oxlint:paths -- <the five files>` (4000M,
  800%,
  1024 tasks):
  exit 0,
  `Found 0 warnings and 0 errors.` and `Finished in 1.2s on 5 files with 492 rules using 8 threads.`
  (`keep/step-6-format-oxlint-five-files-thirteenth-pass.log`).
  The passes before it are kept too,
  each under its own
  name:
  the findings they reported were this round's own and every one was mended in the code rather than silenced.
- `mise run //package/git-policy/cli:test:unit` (6000M,
  800%,
  1024 tasks,
  3300 s):
  exit 0,
  0 `[FAIL]` lines,
  with `[writeUsesLinks]` and its fifteen controls named in the output
  (`keep/step-6-test-unit-whole-package-third-run.log`).
  This is the whole package run:
  the task walks every
  `*.unit.test.ts` the package holds,
  103 files,
  and it takes `--no-fail-fast` in no form because it is a `node` run
  of files and not a `cargo nextest` run;
  a failing file ends it nonzero and names the file,
  which is what the first
  red run of this round's own file did.
- The package's `lint:oxlint` over the whole tree (4000M,
  800%,
  1024 tasks):
  exit 1,
  `Found 714 warnings and 397 errors.` (`keep/step-6-lint-oxlint.log`).
  None of them is on a line of this round's
  final code:
  the findings name `bin/native-source-folder-move.ts` 572 times,
  `bin/native-source-folder-placement.ts` 176 times,
  and this round's files as they stood at that first pass.
  The mover's own two files are `main`'s and belong to the rounds writing them,
  so this round mended its own files and
  left theirs;
  that is a red the mover's rounds own,
  named here rather than fixed here.
- The repository's linter from the worktree's root on each of the five files:
  exit 0 with no finding (`keep/step-6-repository-linter-second-run.log`).
- `mise run //package/git-policy/cli:format:rust -- --check`:
  exit 0 and nothing to rewrite
  (`keep/step-6-format-rust-check.log`).
  No Rust file of this round's changed,
  so the check had nothing of this round's
  to lay out.

Nothing under `src/` changed,
so nothing of this crate was compiled,
no `source_guard` module ran and no rented machine
was made.
The brief's own words for this round are the reason:
this round changes no Rust.
See "What was not run" for what that leaves unverified.

### The same checks once more, after the last merge of `origin/main`

Every one of them ran again on the tip the round ends at,
which is the merge of `origin/main` at `c4988cd448`,
and each answered what it answered before:

- `mise run //package/git-policy/cli:test:unit` over the whole package:
  exit 0,
  no `[FAIL]` line,
  `[writeUsesLinks]` and its fifteen controls named
  (`keep/step-6-test-unit-whole-package-after-the-last-merge.log`).
- `mise run //package/git-policy/cli:lint:types`:
  exit 0 (`keep/step-6-lint-types-after-the-last-merge.log`).
- `mise run //package/git-policy/cli:lint:oxlint:paths` over the five files:
  exit 0,
  `Found 0 warnings and 0 errors.`
  (`keep/step-6-lint-oxlint-paths-after-the-last-merge.log`).
- The repository's linter over the five files and this page:
  exit 0 (`keep/step-6-repository-linter-after-the-last-merge.log`).
- `mise run //package/git-policy/cli:format:rust -- --check`:
  exit 0 (`keep/step-6-format-rust-check-after-the-last-merge.log`).
- The dry run over this crate:
  exit 0,
  `totals: entries read: 968, this tool's: 346, writes: 20, refusals: 326, faults: 0`
  (`keep/step-5-dry-run-over-the-crate-after-the-last-merge.log`),
  which is the same answer the run after the first merge gave,
  so the second merge changed none of it.

## The files this round touched, and the size budget

By `git diff --numstat origin/main...HEAD` over the branch's own commits,
outside test files:

```text
566	0	package/git-policy/cli/bin/native-folder-rule-line.ts
639	0	package/git-policy/cli/bin/native-folder-rule-tree.ts
478	0	package/git-policy/cli/bin/native-link-answers.ts
516	0	package/git-policy/cli/bin/native-write-uses-links.ts
```

That is 2,199 lines added and none removed outside test files.
The test file,
which the budget exempts,
adds 1,001 lines
(`package/git-policy/cli/bin/native-write-uses-links.unit.test.ts`).
No other file of the package changed:
`src/`,
`layout-allow-list/`,
`layout-placement/`,
`mise.toml`,
`doc/planning/` and `doc/decision/` stand as they stood.

The budget is the owner's,
from 2026-12-02:
the package's Rust code stays at about 500,000 lines,
counted by `tokei` as code,
and test files are exempt.
These four files are TypeScript and no `tokei` count of the crate reads them,
so the sum the budget asks for is unchanged by this round:
the crate's Rust is what it was,
and this page adds TypeScript that no Rust count takes.
What the budget's spirit asks of this round is that its own files stay small and cuttable,
and the lint holds each of them to 300 code lines,
which is why there are four.

## What this brief offered, what the round chose, and what each way not taken costs

The brief said a tool is how it proposed the rule be carried,
and that the round may shape it as its own.

- One file or two,
  each with its own `.unit.test.ts`.
  The round made four modules and one test file.
  The lint holds a file to 300 code lines,
  a shape of the package's own,
  so the line reading,
  the tree reading,
  the answering and the command stand apart.
  Way not taken:
  one file,
  which the lint refuses at 1,100 code lines,
  or the two the brief offered,
  which the lint also refuses.
  Cost:
  three more files and three more imports,
  and a reader of one concern reads one file.
- A dry mode by default and a `--write` flag.
  Chosen.
  Way not taken:
  writing by default with `--dry-run` to look,
  which costs a run that ends another round's allow list by accident,
  and the allow list is written by rounds running
  now.
  Cost of the choice:
  the round that applies the tool types one more word.
- One line per entry,
  in the order the list holds them.
  Chosen as offered.
- "A sharper test taken from the linter's own answers".
  The round took the linter's own loop,
  not only the pair:
  two folders in one strongly connected component of the `uses` graph,
  which is what `use_loops`
  (`layout_folder_uses.rs:174`,
  over `layout_loops::find_loops`) computes.
  It refuses nothing more than the pair test
  does on today's list,
  and it is the record's rule in the record's terms.
  It also names,
  for a loop no single line
  names,
  the lines inside the loop.
  Way not taken:
  the pair test alone,
  which a list could pass while its two folders
  reach each other through a third.
  Cost:
  one graph read per run,
  which is a map of 51 folders on this list.
- The brief said a `summary-missing` line is the tool's to close exactly as a `missing-link` line is.
  Chosen,
  and the
  tool checks the group against the crate's group folders,
  so a line about a folder that is no group is refused rather
  than carried out.

Beyond what the brief decided,
the round chose three things:

- The list is written to a file beside it and renamed into place,
  so a write that stops halfway leaves the list as it
  stood.
  A review of this round found the state:
  the allow list is a file rounds write at the same time,
  and a short
  write would take their lines.
  Cost:
  one more file under `layout-allow-list/` during a run,
  gone by its own rename.
- An entry whose link already stands as that entry wants it has its line closed instead of being a fault,
  so a run that stopped halfway is finished by the next one.
  Cost:
  a link the entry itself wants is no longer named as a
  fault,
  which a reader of the exit status might have wanted;
  the line still goes,
  which is the record's rule.
- A folder standing where a link must go is a fault,
  and the tool never writes over it.

## What was not run, and why

- No Rust was compiled and no `source_guard` module ran:
  nothing under `src/` changed,
  and the brief's own words for
  this round are that nothing is compiled.
  The cost is that this round cannot show that `main`'s guards are green on
  its tip;
  the guards read Rust sources,
  and this branch differs from `main` in none of them.
- No rented machine was made,
  for the same reason:
  the package's decision is that this crate's check,
  clippy and tests
  run on one,
  and there is nothing of this round's for them to compile.
  Nothing of a machine's label,
  address or identifier went into any file,
  because no machine existed,
  and no listing of them was asked for either:
  the brief forbids this round every call to a provider's own interface,
  with or without keys,
  and a round that made no machine has none to match to its prefix or to destroy.
- The command itself was not run as a program by a control:
  every control calls `writeUsesLinks` and reads the status it
  answers,
  and the program's own exit path (the `parseArgs` default of `--write` false,
  and the status it assigns) was
  read by this round rather than driven.
  A control that starts `node` over the file costs a child process per control
  and holds the same code;
  the state it would catch,
  a wrong status at the boundary,
  has met no run.
- A short write,
  a link whose target cannot be read,
  and a list that grows between two reads have no control of their
  own.
  The first is answered by the rename,
  the second by a fault that names it,
  the third is no state the tool can see.

## What is open

- The seven entries of the first dry run stand unwritten,
  and the twenty of the run after the merge stand unwritten,
  until a round writes real links.
  This round writes none.
- The `zfs_compatibility_gate` entries wait for the round that renames that folder.
- `mise.toml` holds no task for this tool,
  because three rounds running now name that file;
  a later round may add
  `node bin/native-write-uses-links.ts` as one.
- The whole-tree `lint:oxlint` is red on `main`'s own mover files,
  which this round did not touch.
- No issue is closed by this round:
  issue 6261 is the umbrella and names the whole tree,
  and this round writes no link in the tree.

## The round that wrote this

Worktree `pi-git-policy-cli-one-tool-writes-the-uses-link-a-folder-rule-finding-names-and-deletes-the-line-it-closes`,
branch `feat/git-policy-cli-one-tool-writes-the-uses-link-a-folder-rule-finding-names-and-deletes-the-line-it-closes`,
made from `main` at `ef0e3aed6d`.
Its commits,
in the order they were made:

- `5dedbb2b52`,
  the controls and the skeleton tool,
  red;
- `36222785c5`,
  the tool,
  green;
- `28a1a993e3`,
  the four modules;
- `a338401ac7`,
  the three states the review found and four more controls;
- `26b70ffe24`,
  this page.

Two merges of `origin/main` came after that:
the first brought the policy folder's split and a fix to the fuzz
package's planted entries,
and the second brought a cargo-shadow round's commit and three read-only rounds' reports.
None of them touched this round's files.

The logs every claim above names stand in the run's scratch folder under `keep/`.
Scratch under `~/temp` expires a day after its last change,
so what must outlast the run is this page,
not those logs.
