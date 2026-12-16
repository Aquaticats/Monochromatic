# The word pass in a layout the command line names

Status:
**unapproved and non-final**.
Written by the round that mended the two sites,
from real-Git probes and a cost measurement on this workstation
and from the crate's controls on a rented machine.
The owner declares completion.

What it answers:
whether a person's merge gets the word-level second merge pass when the command line names the repository,
which of those ways still leaves the pass off,
and what one more Git start would have cost.
The pass's own record is `SPEC.md`,
"Word-level second merge pass";
the decision to give a person's merge the pass is `doc/planning/cli-git-merge-auto-resolution.md`.

## What was measured, and where

- The Git-alone probes in "The probes" ran on this workstation,
  in throwaway repositories under the round's scratch folder,
  each command with a `HOME` and an `XDG_RUNTIME_DIR` of its own and no session bus.
  They measure Git,
  never the wrapper.
- The cost measurement in "What one more Git start would have cost" ran the same way,
  in one repository,
  its two arms interleaved.
- The controls and the modules beside them ran on a rented machine,
  because the round's brief forbids compiling this crate on the workstation.
  Their names,
  their red runs and their green runs are in "The controls".
- The transcripts are the scripts' own output,
  with the holder folder written `<holder>`.
  Each script lives in the round's scratch folder,
  which expires a day after its last change,
  so the numbers a reader needs stand here rather than there.

## The probes

The script is `probes-of-what-a-repository-naming-finds.sh`.
Its `PATH` names `/usr/bin` and `/bin` only,
so `git` is the real Git on this account's search path rather than the wrapper that shadows it.
The holder is a repository whose `main` and `topic` edit one line differently,
and a second one whose Git directory sits beside its work tree,
made with `git init --bare` and paired by `--git-dir` and `--work-tree`.

```text
# probes-of-what-a-repository-naming-finds.sh, output
git 2.56.1
the wrapper a bare `git` finds on this account's search path: git version 2.56.1

=== 1 a plain layout, nothing named
cwd: <holder>/plain
argv: git rev-parse --show-toplevel
<holder>/plain
exit: 0

=== 2 a Git directory beside its work tree, nothing named
cwd: <holder>/named/wt
argv: git rev-parse --show-toplevel
fatal: not a git repository (or any parent up to mount point /)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
exit: 128

=== 3 the same, named by the two absolute options
cwd: <holder>/named/wt
argv: git --git-dir=<holder>/named/cfg.git --work-tree=<holder>/named/wt rev-parse --show-toplevel
<holder>/named/wt
exit: 0

=== 4 a relative --git-dir and --work-tree, from the work tree the command runs in
cwd: <holder>/named/wt
argv: git --git-dir=../cfg.git --work-tree=. rev-parse --show-toplevel
<holder>/named/wt
exit: 0

=== 4b the same relative pair read again from the worktree top Git printed
cwd: <holder>/named/wt
argv: git --git-dir=../cfg.git --work-tree=. rev-parse --show-toplevel
<holder>/named/wt
exit: 0

=== 5 the same, named by GIT_DIR and GIT_WORK_TREE in the environment
cwd: <holder>/named/wt
argv: env GIT_DIR=<holder>/named/cfg.git GIT_WORK_TREE=<holder>/named/wt git rev-parse --show-toplevel
<holder>/named/wt
exit: 0

=== 6 the same, from a child whose environment names neither
cwd: <holder>/named/wt
argv: env --unset=GIT_DIR --unset=GIT_WORK_TREE git rev-parse --show-toplevel
fatal: not a git repository (or any parent up to mount point /)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
exit: 128

=== 7 a linked worktree, nothing named
cwd: <holder>/linked
argv: git rev-parse --show-toplevel
<holder>/linked
exit: 0

=== 8 what the identity query answers for a Git directory beside its work tree
cwd: <holder>/named/wt
argv: git --git-dir=<holder>/named/cfg.git --work-tree=<holder>/named/wt rev-parse --path-format=absolute --is-bare-repository --git-dir --git-common-dir --show-toplevel
false
<holder>/named/cfg.git
<holder>/named/cfg.git
<holder>/named/wt
exit: 0

=== 9 what the identity query answers for a linked worktree
cwd: <holder>/linked
argv: git rev-parse --path-format=absolute --is-bare-repository --git-dir --git-common-dir --show-toplevel
false
<holder>/plain/.git/worktrees/linked
<holder>/plain/.git
<holder>/linked
exit: 0

=== 10 a merge tree from the top of a plain layout, nothing named
cwd: <holder>/plain
argv: git merge-tree --write-tree --no-messages main topic
84a63c0d72479b2bec1dbfe9eb202256d9724b26
100644 df967b96a579e45a18b8251732d16804b2e56a55 1	notes.md
100644 b19a1e93bec1317dc6097229e12afaffbfa74dc2 2	notes.md
100644 950b81b7eee953d050aa05a641f8e056c85dd1bd 3	notes.md
exit: 1

=== 11 a merge tree from the top of a Git directory beside its work tree, nothing named
cwd: <holder>/named/wt
argv: git merge-tree --write-tree --no-messages main topic
fatal: not a git repository (or any parent up to mount point /)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
exit: 128

=== 12 a merge tree from the top of the same, named by the absolute pair
cwd: <holder>/named/wt
argv: git --git-dir=<holder>/named/cfg.git --work-tree=<holder>/named/wt merge-tree --write-tree --no-messages main topic
84a63c0d72479b2bec1dbfe9eb202256d9724b26
100644 df967b96a579e45a18b8251732d16804b2e56a55 1	notes.md
100644 b19a1e93bec1317dc6097229e12afaffbfa74dc2 2	notes.md
100644 950b81b7eee953d050aa05a641f8e056c85dd1bd 3	notes.md
exit: 1

=== 13 a merge tree from the top of a linked worktree, nothing named
cwd: <holder>/linked
argv: git merge-tree --write-tree --no-messages main topic
84a63c0d72479b2bec1dbfe9eb202256d9724b26
100644 df967b96a579e45a18b8251732d16804b2e56a55 1	notes.md
100644 b19a1e93bec1317dc6097229e12afaffbfa74dc2 2	notes.md
100644 950b81b7eee953d050aa05a641f8e056c85dd1bd 3	notes.md
exit: 1

=== 14 a configuration option does not move what a walk-up finds
cwd: <holder>/plain
argv: git -c user.name=Probe rev-parse --show-toplevel
<holder>/plain
exit: 0

=== 15 --show-object-format, for comparison with the in-process reader
cwd: <holder>/plain
argv: git rev-parse --show-object-format
sha1
exit: 0

=== 16 a check-attr from the top of a Git directory beside its work tree, nothing named
cwd: <holder>/named/wt
argv: git check-attr merge notes.md
fatal: not a git repository (or any parent up to mount point /)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
exit: 128

=== 17 a relative --git-dir behind a -C, read from the directory the command runs in
cwd: <holder>/named
argv: git -C wt --git-dir=../cfg.git --work-tree=. rev-parse --show-toplevel
<holder>/named/wt
exit: 0

=== 18 the same prefix read again from the worktree top Git printed
cwd: <holder>/named/wt
argv: git -C wt --git-dir=../cfg.git --work-tree=. rev-parse --show-toplevel
fatal: cannot change to 'wt': No such file or directory
exit: 128
```

What the probes say:

- Probes 1,
  7 and 10:
  a plain layout and a linked worktree are found from inside them by discovery,
  and a merge tree is computed there.
- Probes 2,
  6,
  11 and 16:
  a work tree whose Git directory sits beside it holds no `.git`,
  so `rev-parse --show-toplevel`,
  `merge-tree` and `check-attr` started at its top find no repository
  and end with status 128.
  That is the shape of both sites' defect,
  because the stopped merge's pass and the merge from objects both start Git at the top of the work tree.
- Probes 3,
  4 and 5:
  the same repository is found when it is named by `--git-dir` with `--work-tree`,
  by a relative pair read from the directory the command runs in,
  and by `GIT_DIR` with `GIT_WORK_TREE`.
- Probes 17 and 18:
  the pair names the repository from the directory the command runs in (status 0),
  and the same prefix read again from the worktree top Git printed fails (`cannot change to 'wt'`,
  status 128).
  That is why the layout and every start of the pass take the locations Git answered rather than the command line's
  tokens.
- Probes 8 and 9:
  the identity query answers `false` for `--is-bare-repository` in both layouts and gives the Git directory,
  the common directory and the worktree top.
  A Git directory beside its work tree is a main worktree whose Git directory is also its common directory;
  a linked worktree's Git directory is `<common>/worktrees/<name>`.
- Probes 14 and 15:
  a `-c` option moves nothing a walk-up finds,
  and Git's own answer for the object format is `sha1`.

## The probes the earlier round kept no output for

The round merged as `9822f91de4` ran three Git-alone probes of what a selection names and kept no output;
the second pass over its work recorded only their exit statuses,
0,
128 and 128,
and its own account of what they measured.
Their commands are not recoverable,
so this round measured the same three facts again:

- a relative `--git-dir` with `--work-tree`,
  resolved from the directory the command runs in:
  probe 17,
  status 0;
- the same prefix read again from the worktree top Git printed:
  probe 18,
  status 128;
- a work tree whose Git directory sits beside it,
  with nothing named:
  probe 2,
  status 128.

## Where the layout comes from now

The pass reads the layout twice:
before the command,
to know which paths were already unmerged,
and after it,
to read the conflicts.
Before this change both reads went through the walk-up reader
(`repo_read_layout::read_layout_after_success_for`),
which answers nothing for any global option but `-C`
(`repo_read_layout_disk_and_directory_facts::start_directory`) and for a `GIT_` variable that can move discovery
(`repo_read_layout_environment_rules::environment_is_plain`).
The pass was therefore off,
silently,
for every command line that named its repository.

Now the walk-up reader is asked first,
so a plain layout behaves exactly as before,
and when it declines the layout is built from the identity the invocation already located
(`repo_read_layout_from_identity::layout_from_identity`):
the Git directory,
the common directory and the worktree top Git printed,
and the object format,
read from the common directory's own configuration file,
which is the file Git reads it from (`read_repository_format` in `setup.c`).
No Git start is added.
Both sites then name that repository for every Git they start at the top of the work tree
(`repository_selection::of_identity`,
which is the per-worktree pair,
so a linked worktree gets its own Git directory and not the common one).
The isolated merge's read of the ignored untracked files is the third start of that shape,
and it names the same pair.

## What one more Git start would have cost

Read as the alternative:
if the object format had been learned from `git rev-parse --show-object-format` instead of from the configuration file,
each merge whose layout the walk-up reader declines would start Git once more.
The two arms run in one repository whose Git directory sits beside its work tree,
alternating,
twelve rounds:

- arm A:
  the merge the person types (`merge --quiet --no-ff --no-edit topic`),
  which does not conflict;
- arm B:
  one `git rev-parse --show-object-format` with the same options.

```text
# what-one-more-git-start-would-cost.sh, output
repository: a Git directory beside its work tree; base commit c8c66bf8fa3037d6283de9a7d0d86618f7c2ba11
rounds: 12, arms interleaved A (merge that does not conflict) then B (one rev-parse)

arm microseconds status
A 8189 0
B 2406 0
A 7985 0
B 2147 0
A 7169 0
B 2490 0
A 6281 0
B 2522 0
A 9196 0
B 2806 0
A 7761 0
B 3925 0
A 8398 0
B 3453 0
A 8693 0
B 3099 0
A 6903 0
B 3765 0
A 7377 0
B 2243 0
A 6321 0
B 3339 0
A 7375 0
B 2387 0

A rounds: 12, median 7377 us, least 6281 us, most 9196 us
B rounds: 12, median 2522 us, least 2147 us, most 3925 us
ratio of medians B/A: 0.3419
per-round B/A ranges from 0.3356 to 0.4331
```

One start of Git is about a third of a merge that does not conflict,
which is why the layout reads the configuration file rather than asking Git.
This measures Git alone and not the wrapper,
and it is why no measurement of a wrapper merge's cost appears here:
nothing was added to it.

## The controls

Library controls,
run on the rented machine:

- `merge::merge_second_pass_worktree::a_named_repository_tests`
  (`src/native/merge/merge_second_pass_worktree_a_named_repository_tests.rs`) drives the stopped-merge site.
  It runs the person's own command line through real Git and then the wrapper's `watch_before` and `resolve_after`,
  and reads the file,
  the index and standard error.
- `merge::merge_isolation_round::repository_tests` drives the merge computed from objects through `run_isolated_merge`,
  which is the entry `index_writer_forward` reaches.

Each control,
with its red run and its green run:

- `a_merge_that_names_its_repository_by_git_dir_and_work_tree_gets_the_word_pass`.
  Red:
  `left: ["md1b.md"], right: []`,
  the conflict still unmerged.
  Green:
  `PASS [0.201s]`.
- `a_merge_that_names_its_repository_by_a_configuration_option_gets_the_word_pass`.
  Red:
  the same assertion.
  Green:
  `PASS [0.207s]`.
- `a_merge_that_names_its_repository_by_the_environment_gets_the_word_pass`.
  Red:
  the same assertion.
  Green:
  `PASS [0.180s]`.
- `a_merge_with_an_index_of_its_own_is_told_the_pass_did_not_run`.
  Red:
  `the person is told the pass did not run:` with nothing after it,
  so nothing was printed.
  Green:
  `PASS [0.126s]`.
- `an_isolated_merge_in_a_repository_the_command_line_names_is_completed`.
  Red:
  `the merge was completed by the wrapper: Forward { notice: None }`,
  so the merge was handed to native Git.
  Green:
  `PASS [0.282s]`.
- `an_isolated_merge_in_a_linked_worktree_is_completed`.
  Green before the change and after it:
  `PASS [0.172s]` and `PASS [0.294s]`.
  This one is a regression guard rather than a control of the fix:
  a linked worktree holds a `.git` file,
  so a start at its top finds the repository by discovery,
  and the isolated site was never red there.

The six controls by their full names,
which are the names these runs printed:

```text
# the six controls, with the fix out of the worktree and with it in
merge::merge_second_pass_worktree::a_named_repository_tests::a_merge_that_names_its_repository_by_git_dir_and_work_tree_gets_the_word_pass
merge::merge_second_pass_worktree::a_named_repository_tests::a_merge_that_names_its_repository_by_a_configuration_option_gets_the_word_pass
merge::merge_second_pass_worktree::a_named_repository_tests::a_merge_that_names_its_repository_by_the_environment_gets_the_word_pass
merge::merge_second_pass_worktree::a_named_repository_tests::a_merge_with_an_index_of_its_own_is_told_the_pass_did_not_run
merge::merge_isolation_round::repository_tests::an_isolated_merge_in_a_repository_the_command_line_names_is_completed
merge::merge_isolation_round::repository_tests::an_isolated_merge_in_a_linked_worktree_is_completed
```

## The runs

Every run is `mise run //package/git-policy/cli:native:rented:<action> -- zl-r1`,
on the one `c3-16-flex` machine this round rented and destroyed.
The three runs of this table were made on the branch after `origin/main` was merged into it.

- `native:rented:check`,
  whose cargo line is `cargo check --locked --offline --all-targets`,
  ended `Finished dev profile [unoptimized + partial debuginfo] target(s) in 46.56s`
  and `check exit 0`.
- `native:rented:clippy`,
  whose cargo line is `cargo clippy --locked --offline --all-targets -- -D warnings`,
  ended `Finished dev profile [unoptimized + partial debuginfo] target(s) in 56.53s` with no finding,
  and `clippy exit 0`.
- `native:rented:test` over the modules of the change ended `Summary [3.968s] 61 tests run: 61 passed, 11859 skipped`,
  and `test exit 0`.
- `native:rented:test` over the six controls with the fix out of the worktree ended
  `Summary [0.187s] 6 tests run: 1 passed, 5 failed`,
  and the one that passed is the linked-worktree control.
  The five that failed are the four stopped-site controls and the isolated-merge control of the named repository.
- `native:rented:test` over the `source_guard` controls that read the whole tree ended
  `Summary [2.799s] 25 tests run: 25 passed`.
- `native:rented:test` over the whole `source_guard` module ended `63/247 tests run: 61 passed, 2 failed`,
  and nextest then stopped the run and left 184 tests unrun.
  The two failures are `source_guard::every_test_wait_is_bounded_tests::every_excused_site_is_still_a_wait`
  and `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`,
  both naming one site,
  `testing/fixture_executable.rs:60` and `:62`,
  which this round does not touch.
  They are the two the package's guide records as failing on a rented machine since `5db5ae6aea` moved the line
  an excuse names
  (`doc/how-to-write-this-packages-code-and-tests.md`,
  "What cannot run there").

## The one way of naming the repository that leaves the pass off

`GIT_INDEX_FILE` gives the command an index of its own.
The pass reads the conflicts from the worktree's own index,
before the command and after it,
so with this variable set it would compare two different indexes
and could stage a resolution over a conflict the command never wrote.
It stays off,
and the wrapper says so on standard error when the index the variable names holds conflict stages:

```text
# the sentence a control pins,
# src/native/merge/merge_second_pass_worktree_a_named_repository_tests.rs,
# the constant THE_SENTENCE_WITH_AN_INDEX_OF_ITS_OWN
monochromatic-git-policy-cli: the word-level merge pass did not run:
GIT_INDEX_FILE names an index other than the worktree's own,
and the pass reads the conflicts a merge leaves from the worktree's index.
Unset GIT_INDEX_FILE to give this merge the word pass,
or resolve the conflicts Git listed and finish as you would with Git alone.
```

The control `a_merge_with_an_index_of_its_own_is_told_the_pass_did_not_run` asserts that whole line,
so a change to the words fails a control rather than leaving this record stale.

A bare repository,
and a directory inside a Git directory,
have no worktree for the pass to write,
and the identity answers `BareRepository` or `OutsideWorktree` for them.
Git refuses a merge in a bare repository itself (`fatal: this operation must be run in a work tree`),
so no conflict is created there to leave unnarrated.

## What this does not measure

- The wrapper's own routing to the two sites:
  the controls call the functions `index_writer_forward_step` and `index_writer_forward` call,
  and no run of the built executable reaches them here,
  because the round's brief forbids
  building this crate on this workstation and the rented machine's test task runs the library target only.
  The binary-level controls of `src/native/binary/` are the crate's person-level controls for this pass,
  and none ran.
- A merge that carries the person's own edits in the paths it changes:
  its carry starts Git at the top of the work tree
  with no repository named (`merge_isolation_carry_apply_at_the_worktree_top::runner_of`,
  and the `worktree_state_awaiting` calls beside it),
  which is the same shape the pass had,
  and no control here measures it.
