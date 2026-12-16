# The guard's reads describe the worktree from its top, whatever directory the form was typed in

Round of 2026-12-06T13:44:09-05:00.
Unapproved and non-final.
The owner declares completion,
and nothing here is a release.

What this page holds.
The second-pass read of `0.6.1-alpha.62` found three reads of the discard guard that describe the caller's directory,
while the checks that use them are anchored at the worktree's top.
That finding is M1 of `doc/second-pass-read-of-0.6.1-alpha.62-of-2026-12-06-commits-pushes-merges-and-the-rest.md`.
This page records what the round confirmed,
the control it added,
the change it made,
and every check it ran.

## Step 1. The state on `main`, confirmed with file and line

`main` at `2b1aaab6a9` (2026-12-06T13:39:42-05:00),
which is the branch's base after one merge of `origin/main`.
Paths here are relative to `package/git-policy/cli`.

The tree a forced form writes.
`src/native/repo_read/repository_facts_the_tree_a_form_writes.rs:92` ran `["ls-tree", "-r", "-z", "--name-only"]`,
with no `--full-tree`,
and `src/native/repo_read/git_metadata.rs` starts that Git in the wrapper's own directory,
so Git listed the caller's subtree,
named relative to it.
Each name was then asked anchored at the top,
where it names no path the tree holds.

The marks listing.
`src/native/repo_read/repository_facts_the_marks_the_index_hides.rs:102` to `:111` ran
`--no-optional-locks ls-files --cached --stage -v -z --full-name`,
with no `-C` and no pathspec,
from the caller's directory,
so it listed only the caller's subtree.
`hashed` in the same file already ran its `hash-object` with `-C <top>`.

The written paths of a forced `mv` and `checkout-index`.
`src/native/command/command_discard_written_paths.rs:124` to `:156` and `:175` to `:207` kept the raw command words,
which Git reads relative to the caller's directory.
They went to the top-anchored questions of `entries_at` in
`src/native/repo_read/repository_facts_entries_in_the_way.rs`,
whose pathspec magic is `:(top,literal)`.

### Git's own behaviour, measured once in a throwaway repository

Measured with Git 2.56.1 through the workspace's `git`,
which forwards reads,
in a throwaway repository under the round's scratch folder,
with a linked worktree and a branch `topic` that holds files outside its `sub/` directory.

- `git ls-tree -r -z --name-only topic` typed in `sub/` printed `inside.txt` and `tracked.txt`,
  the caller's subtree named relative to it,
  and with `--full-tree` it printed the tree's paths from the top.
- `git ls-files --cached --stage -v -z --full-name` typed in `sub/` printed one entry,
  `sub/tracked.txt`,
  and `git -C <top> ls-files ...` printed every entry of the index.
- A top-level entry behind `skip-worktree` printed as `S ... marked.txt` from the top,
  and was absent from the listing typed in `sub/`,
  while `git status --short` printed nothing about its edited copy.
- `git rev-parse --show-prefix` typed in `sub/` printed `sub/`,
  and at the top it printed an empty line.
- A forced tree write typed in `sub/` ran,
  such as `checkout --force topic`,
  `switch --force topic`,
  `reset --hard topic` or `read-tree --reset -u topic`,
  and replaced the person's untracked file at the top where that tree holds it.
- `git mv --force tracked.txt ../outside.txt` typed in `sub/` ran,
  and replaced the top-level untracked `outside.txt` with the moved file.
- `git checkout-index -f --prefix=out/ -- ../a.txt` typed in `sub/` ran,
  and replaced the top-level untracked `out/a.txt` with the index's bytes,
  while the top-anchored question the guard asks matched nothing.
- `git checkout --ignore-skip-worktree-bits -- ../marked.txt` typed in `sub/` ran,
  and replaced the person's bytes behind the `skip-worktree` mark with the index's.

Two shapes the measurement corrected,
against the finding's second bullet.

- `git checkout-index --prefix=<value>` is joined to the worktree's top,
  not to the caller's directory:
  `--prefix=zz/ --all` typed in `sub/` wrote `<top>/zz/sub/tracked.txt`.
- `git checkout-index --all` writes only the entries below the caller's directory,
  so the index listing the guard already makes from that directory matches what `--all` writes.
  What is read from the caller's directory is the positional path word,
  `-- ../a.txt`,
  and that is the one gap of `checkout-index` this round mends.

## Step 2. The control, and its log before the change

The control is `a_forced_form_typed_below_the_top_judges_the_paths_outside_that_directory`,
in `src/native/binary/binary_discard_tests.rs`,
committed alone as `c8236e05b9`.
It types each forced form in the fixture worktree's `sub/`,
with `require-root` at `off`,
over a path outside that directory whose bytes stand there.

- The four tree writes over an untracked `outside.txt` at the top.
- A forced `mv` whose destination is `../outside.txt`.
- A `checkout-index` whose positional word is `../a.txt`,
  under its prefix.
- A `checkout --ignore-skip-worktree-bits` over an edit behind a mark at the top,
  which no status names.

Its run before the change failed by name at its first arm:

```text
thread 'discard::a_forced_form_typed_below_the_top_judges_the_paths_outside_that_directory' (28129) panicked at src/native/binary/binary_discard_tests.rs:3903:5:
a checkout typed in sub ran over the edit behind skip-worktree at the top:
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1533 filtered out; finished in 1.26s
```

That is an assertion failure and not a build,
and the build under it compiled the crate.

## Step 3. The change

Committed as `3657894065`.

- The tree read asks `ls-tree -r -z --name-only --full-tree`,
  so every name is a path from the top,
  whatever directory the command is typed in.
- The marks listing runs with `-C` the top,
  as `hashed` in the same file already did,
  and the top is named before the listing is asked.
- The words of a forced `mv` and `checkout-index` are read from the top:
  the location's prefix is put in front of each word,
  and every `.` is dropped and every `..` taken back,
  so `../outside.txt` typed in `sub/` is asked as `outside.txt`.
- The index's own paths and the command's `--prefix` are left as they are,
  because Git joins the prefix at the top and `--all` is limited to the caller's directory.

## Step 4. The crate's checks on a rented machine

Every call ran on one `c3-16-flex` machine whose name begins `eb-`,
with `MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`,
in its own `systemd-run --user --scope` inside `agent-work.slice`,
and with a bound of its own.
Each run's whole output stayed in the round's own scratch folder,
which expires a day after the round,
so what this page rests on is the counts and lines quoted here.
Four sets ran after the mends,
two after the merge of `1deecac7b7`,
one after the merge of `c8bda7481e`,
one after the merge of `aba077a693`,
and each of them reproduced the same five counts.
The figures below are the first of them,
and the last one ran on a machine made for it after this page's last commit.

The first set ran on the merged tree before this page.

- `native:rented:check` ended 0,
  with `Finished dev profile ... in 43.28s` for the crate and `15.45s` for the fuzz sidecar,
  and 6,725 MiB in use at its highest.
  Its own line named the files main's merge brought,
  so the crate was compiled on the merged tree and not read from a stale build.
- `native:rented:clippy` ended 0,
  with `Finished dev profile ... in 59.78s` and 7,697 MiB.
- `native:rented:test:binary` with the module path `discard::` started 48 tests,
  and its summary line is `48 tests run: 48 passed, 1489 skipped`.
  Two of its PASS lines are the controls this round names:

```text
PASS [   0.791s] (21/48) monochromatic-git-policy-cli::native_binary discard::a_forced_form_typed_below_the_top_judges_the_paths_outside_that_directory
PASS [   0.864s] (24/48) monochromatic-git-policy-cli::native_binary discard::a_forced_form_never_writes_over_an_entry_git_did_not_put_there
```

- `native:rented:test` with the module paths `repo_read::` and `command::` started 738 tests,
  and its summary line is `738 tests run: 738 passed, 11799 skipped`.
  The filter `command::` also matches a name that holds it as a substring,
  such as `worktree_convert_command::`,
  so the count covers more than the `command` folder.
  Of those,
  258 PASS lines stand under `repo_read::`,
  321 under `command::`,
  and 5 under `repo_read::repository_facts_the_marks_the_index_hides::tests::`,
  which is the one `_tests.rs` file beside a file this round changed,
  with no FAIL line under it.
- `native:rented:test` with the module path `source_guard` started 272 tests,
  and its summary line is `272 tests run: 272 passed, 12265 skipped`.

A later set ran after each page commit,
and each reproduced those five with the same counts.
and its `check` and `clippy` ended 0.

## Files this round touched, and why

`src/native/repo_read/repository_facts_the_tree_a_form_writes.rs`.
Its `ls-tree` now asks `--full-tree`,
which is the mend of the first read.

`src/native/repo_read/repository_facts_the_marks_the_index_hides.rs`.
Its listing asks with `-C` the top,
the top is named before the listing is asked,
and the one-use newline predicate is written where the reply is split,
which keeps the file at the linter's 300 code lines.

`src/native/command/command_discard_written_paths.rs`.
`checkout_index_written_paths` and `move_written_paths` now take the directory the command runs in,
and `resolved_below` turns a word into a path from the top.

`src/native/repo_read/repository_facts_entries_in_the_way.rs`.
It reads that directory from the location answer and passes it to the two functions.

`src/native/binary/binary_discard_tests.rs`.
The control and its fixture helper.

`doc/the-guards-reads-describe-the-worktree-from-its-top-2026-12-06.md`.
This page.

## The diff's size

Measured with `git diff --numstat origin/main...HEAD` from the repository's top level.

- The Rust outside test files carry 129 lines added and 35 removed,
  over four files,
  of which `tokei` counts 712 code lines against main's 669,
  so 43 more code lines,
  and the rest of the additions are the doc comments this crate asks for.
- The test file `binary_discard_tests.rs` carries 207 lines added and none removed.
- This page carries 264 lines added.

## What was not verified, and what was not run

An absolute positional word.
`git checkout-index -f --prefix=out/ -- /an/absolute/path` names a place outside the worktree,
where no question anchored at the top can reach,
and the guard leaves such a word as Git typed it.
No run has met it,
and the mended `resolved_below` states the limit beside itself.
Mended on 2026-12-06 by `cdbebbb544`,
which replaced `resolved_below` with `normalized_below` and `word_below_the_top`
in `command_discard_written_paths_from_the_top.rs`:
see `doc/the-word-of-a-forced-form-is-read-from-the-worktree-s-top-2026-12-06.md`.

`SPEC.md` still prints the tree read as `git ls-tree -r -z --name-only <revision>`,
without `--full-tree`.
This round mended no line of it,
because other rounds write that file today.

The whole library and the whole executable target were not run whole.
The modules this round changed,
and the whole `source_guard` module,
were run by name,
and the log of each is named below.

Windows was not built or run,
which is what the crate's own blocks for it already say.

## Choices the brief left open

The shape of a resolved word.
`resolved_below` resolves `.` and `..` itself,
and the way not taken is to put the prefix in front of the word unchanged.
`sub/../outside.txt` matches nothing anchored at the top,
which is the gap this round mends,
so that way loses.

Where the caller's prefix comes from.
The location answer of the facts interface names it,
and the way not taken is the layout reader alone,
which declines for a configuration it does not fully understand and would leave the words unresolved.
The location answer asks Git in that state,
once per command,
and remembers it.

The index listing and the command's own prefix.
Neither is changed.
The measurement shows Git joins `--prefix` at the top and limits `--all` to the caller's directory,
so putting `-C` there would ask about paths `--all` does not write.

The line cap of the marks file.
The mend is three code lines,
and the cut is the one-use newline predicate,
written where it is used.
The way not taken is to split the file into siblings,
which is the larger change the next round may need.

The pages other rounds write.
`SPEC.md` and the second-pass read were left as they are,
so no merge of this branch conflicts with a round writing their lines.
The cost is that a reader of the read page learns of this mend only from this page.
