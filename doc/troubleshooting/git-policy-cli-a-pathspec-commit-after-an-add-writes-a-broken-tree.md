# `monochromatic-git-policy-cli` 0.6.1-alpha.62 lands a broken tree when a named-path commit follows `git add`

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_commit_shape_tree_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_commit_shape_tree_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/commit/commit_carried_additions.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_carried_additions.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c84ebee5c0`.
`package/git-policy/cli/src/native/commit/commit_index_checks.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_checks.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c84ebee5c0`.
`package/git-policy/cli/src/native/commit/commit_index_entries_at_named_paths.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_entries_at_named_paths.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c84ebee5c0`.
`package/git-policy/cli/src/native/commit/commit_preparation.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_preparation.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c84ebee5c0`.
`package/git-policy/cli/src/native/landing/service_native.rs` is now `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_native.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `cc9762a824`.

Recorded `2026-12-06T14:40:04-05:00` against `monochromatic-git-policy-cli` 0.6.1-alpha.62
(`package/git-policy/cli/Cargo.toml:3`,
released by `c2a49086ce`,
`2026-12-06T17:48:16Z`),
over real Git 2.56.1.

## Symptom

A commit made through the wrapper lands a commit object whose tree holds one directory twice,
so the branch publishes a tree plain Git reads as broken:

```text
$ git fsck --strict --no-dangling
error in tree 2c152e5361829150dfe15b8ea71fdb96a382c2f1: treeNotSorted: not properly sorted
```

Nothing on the commit's own output says so:
the wrapper exits 0,
the commit lands,
and the damage is visible only to a read of the tree it landed:

```text
$ git cat-file -p HEAD^{tree}
040000 tree 4b36dfd79db36d8c59d1fb032de66b57f0457b65	a
040000 tree 52bc1b13d4515801db158fa41cc8d01fa25323b5	z
040000 tree 4b36dfd79db36d8c59d1fb032de66b57f0457b65	a
040000 tree 52bc1b13d4515801db158fa41cc8d01fa25323b5	z

$ git ls-tree -r --name-only HEAD
a/base.txt
z/y.txt
a/base.txt
z/y.txt
```

The real index is left holding the entries the duplicate replaced as staged deletions,
so the worktree a person sees beside that commit is not the tree the commit holds:

```text
$ git status --short
D  a/base.txt
A  a/x.txt
D  z/y.txt
```

The branch's own diff reads that tree as a change to a file the base already carried,
and lists one path twice:

```text
$ git diff --name-only HEAD~1...HEAD
z/y.txt
a/base.txt
z/y.txt
```

The trigger is a named-path commit made after `git add` staged at least two additions at paths it names,
when the names on the command line are not in the index's own order of those paths.
The surface that met it first is a control of another package:
`package/mvm/cli/src/the-scan-reads-the-checkout-it-was-started-in.unit.test.ts`
built its fixture with `git add -- package/mvm/cli/mise.toml doc/evidence.txt`
and then `git commit --message ... -- package/mvm/cli/mise.toml doc/evidence.txt`,
so the file the fixture expected the scan to find in the branch's tree
was read by the scan out of the diff as an added line,
and the case failed on the finding's class.

## Root cause

The wrapper's named-path commit builds a private index and lands it.
The additions the real index stages at the selected paths are carried into that private index
(`package/git-policy/cli/src/native/commit/commit_index_checks.rs:165`):

```rust
    let named: Vec<&OsString> = pathspecs.iter().collect();
```

`pathspecs` keeps the caller's order,
and `additions_at_named_paths` walks that order
(`package/git-policy/cli/src/native/commit/commit_index_entries_at_named_paths.rs:303`):

```rust
    for path in &spelled {
        let Some(entry) = held.get(path) else {
            continue;
        };
```

and pushes each carried entry in that same order,
with nothing sorting them afterwards
(`package/git-policy/cli/src/native/commit/commit_index_entries_at_named_paths.rs:317`):

```rust
        entries.push(CarriedAddition {
            stat: entry.stat,
            mode: entry.mode,
            id: entry.id.clone(),
            path: path.clone(),
        });
```

The write that merges them into the private index assumes both lists are sorted
(`package/git-policy/cli/src/native/commit/commit_carried_additions.rs:246`):

```rust
fn with_carried(
    held: Vec<FullEntry>,
    carried: Vec<FullEntry>,
) -> Vec<FullEntry> {
```

and its own doc comment states what an index whose entries are out of order is
(`package/git-policy/cli/src/native/commit/commit_carried_additions.rs:232`):

```text
///  in the path order Git writes an index in.
/// Why:
///  Git reads an index whose entries are out of order as a file it cannot use,
```

The merge compares the two lists head to head and never sorts either of them
(`package/git-policy/cli/src/native/commit/commit_carried_additions.rs:258`):

```rust
                carried_one.path.cmp(&held_one.path) != Ordering::Greater
```

A carried list in the caller's order therefore leaves the assembled entry list out of order,
and that list is what the private index is written from
(`package/git-policy/cli/src/native/commit/commit_carried_additions.rs:188`):

```rust
    index.entries = with_carried(held, carried);
```

When the caller's order happens to be the index's order the merge is sorted and the commit is clean,
which is why the same command line with its two names swapped lands a correct tree.

Traced `2026-12-06T16:10:00-05:00` by the round that fixed it
(`package/git-policy/cli/doc/a-named-path-commit-writes-the-tree-in-gits-order-2026-12-06.md`):
the tree is written by real Git's own `commit`,
which `package/git-policy/cli/src/native/commit/commit_preparation.rs:193` gives the subcommand and
`:270` the private index as `GIT_INDEX_FILE`,
and which `package/git-policy/cli/src/native/landing/service_native.rs:287` runs.
That child writes the tree from the private index in the order its entries stand in,
which is how an out-of-order index lands an out-of-order tree and a repeated entry twice.
That route is the one a commit takes when Git builds it,
which is the route of every commit whose configuration names a native commit key (a signed commit among them);
a named-path commit whose message is embedded and whose configuration names none of those keys
has its commit built by the service with `git fast-import`,
which sorts the trees it writes.

## Verification

The control that rules the wrapper out is the same sequence through plain Git 2.56.1
(`/usr/sbin/git` inside `localhost/git-policy-native-test-base`),
which lands the clean tree every time.

The harness:

```sh
# the wrapper is on PATH as `git` in this repository's checkout
folder=$(mktemp --directory "${HOME}/temp/agent/staged-named-path-commit.XXXXXXXX")
cd "$folder"
git init --quiet --initial-branch=main .
git config user.email control@example.invalid
git config user.name control
mkdir -p a z
printf 'base\n' > a/base.txt
git commit --quiet --message base -- a/base.txt
printf 'x\n' > a/x.txt
printf 'y\n' > z/y.txt
git add -- a/x.txt z/y.txt
git commit --quiet --message 'names paths out of index order' -- z/y.txt a/x.txt
git fsck --strict --no-dangling
```

### Lands a broken tree

- `git add -- a/x.txt z/y.txt` then `git commit -- z/y.txt a/x.txt`:
  the root tree holds `a` and `z` twice,
  and `git fsck` says `treeNotSorted`.
- `git add -- a/x.txt a/y.txt` then `git commit -- a/y.txt a/x.txt`,
  where both names sit in one directory:
  the tree of `a` holds `base.txt`,
  `y.txt`,
  `x.txt`,
  `y.txt`,
  and `git fsck` says `treeNotSorted`.
- The same two shapes run through plain Git 2.56.1:
  one entry per path,
  and `git fsck` prints nothing.

### Lands the tree Git lands

- `git commit -- z/y.txt a/x.txt` with nothing staged before it.
- `git add -- a/x.txt z/y.txt` then `git commit -- a/x.txt z/y.txt`,
  naming the paths in index order.
- `git add -- z/y.txt a/x.txt` then `git commit -- a/x.txt z/y.txt`,
  naming them in index order after an `add` in the other order:
  the `add`'s own order changes nothing.
- `git add -- a/x.txt z/y.txt` then `git commit --no-only`
  (`commit-only/pathspec-required` is satisfied by `--no-only`):
  the whole index lands,
  one entry per path.

The linked worktree the mvm control commits in is not part of the trigger:
a plain repository and a linked worktree each landed the broken tree in this round's probes,
and the clean shapes were clean in both.

## Verified workarounds

These were the workarounds while the wrapper held the defect;
since the fix named under "Upstream filing decision" none of them is needed,
and a commit may name its paths in any order.
That holds for a wrapper built from `main` at or after `0b1eeb1ce7` (2026-12-06);
the installed `0.6.1-alpha.62` and every release before it still write such trees,
so until the next release a commit of new paths names them in byte order.

- Name the paths in a `git commit --message <text> -- <paths>` and stage nothing before it.
  Tradeoff:
  a caller that wants a file's staged content,
  rather than its worktree content,
  committed has to say so another way,
  because the commit reads the worktree for every named path.
  This is the shape `AGENTS.md` rule `XSG` already asks for,
  and it is the one the mvm control now uses.
- Or name the paths in the order `git ls-files` lists them.
  Tradeoff:
  the order of names on a command line is no part of what a commit may mean,
  so a caller has to know the index's order to be safe,
  and a path renamed or added beside another can move it.
- Or stage,
  then commit the whole index with `--no-only`.
  Tradeoff:
  every other staged path lands too,
  which is a different commit from the one the caller named.

## What does not work

- Reordering the `git add` and leaving the commit's names out of order:
  the tree is still broken,
  so the `add`'s order is not the input that decides it.
- A plain repository and a linked worktree:
  each landed the same broken tree,
  so a worktree is not the input either.

## Upstream filing decision

There is no upstream to file against:
`monochromatic-git-policy-cli` is this repository's own crate
(`package/git-policy/cli`),
so the six-constraint check is walked against the project's own tracker,
not a third party's.
`.out-of-scope/` was read on `2026-12-06T14:42:54-05:00`
and holds no exemption naming the wrapper or a bug class this belongs to.

1.  Is it really upstream's fault:
    yes,
    the code read above is the wrapper's,
    not Git's;
   the plain-Git arm of the harness lands the clean tree.
2.  Can it be fixed here:
    yes,
    the fix is one sorted carried list,
    either by sorting in `additions_at_named_paths` or by sorting `carried` before `with_carried`.
3.  Is the use case supported:
    yes,
    the crate's own controls stage new files before a named-path commit
   (`package/git-policy/cli/src/native/binary/binary_commit_shape_tree_tests.rs`).
   The only shape there that stages before its commit is the new-files one,
   and it names `new000.txt` up to `new023.txt`,
    which is the index's own order,
   which is why that control passes.
4.  Would the repository welcome the change:
    yes,
    it is our crate and the change is a fix.
5.  Will it be fixed:
    not by this round.
    Nothing here says otherwise.
6.  Is a minimal fix prototyped:
    no.
   `AGENTS.md` sends every change to this crate to a rented machine,
   and this round has none,
   so nothing of the crate was built or edited here.

No GitHub issue was filed by this round,
and no commit it made carries a closing line.
The fix,
its two controls and the trace of the tree writer came from another round of `2026-12-06`,
and are recorded in `package/git-policy/cli/doc/a-named-path-commit-writes-the-tree-in-gits-order-2026-12-06.md`:
the carried additions are now sorted into Git's own index order and a repeated path is dropped,
so the shapes this page records all land the tree Git lands.

## Where the first case was mended

`package/mvm/cli/src/the-scan-reads-the-checkout-it-was-started-in.unit.test.ts`
staged each of its three fixture commits and then named the same paths.
Its third commit named `package/mvm/cli/mise.toml` before `doc/evidence.txt`,
which is not their index order,
so its branch held a broken tree and its tree read found a file the base commit carried.
The fixture now stages nothing and names every path in the commit alone,
which is the first workaround in section `Where the first case was mended`;
every assertion the file holds is unchanged.

## Historical tree in the home snapshot at 2026-12-12T20:15:08+00:00

Codex found a second shape of `treeNotSorted` while checking the
[workstation snapshot](../runbook/zfs-sanoid-coverage-and-the-space-guard.md).
The probe did not determine which program wrote this tree.
The raw bytes,
including Git's type and size header for hashing,
gave the reported object ID `9ed3b94e76c0fab010ecaf34bef4c0bb945628c6`.
All 323 names were distinct.
One adjacent pair was out of order.
`layout_allow_list_counted_work.rs` preceded `layout_allow_entries_counted_work.rs`.

A walk of `main` found 729,171 objects.
A walk of every saved ref and the index found 808,897.
Neither included this tree.
Adding the tree itself to the walk produced 808,898 objects and exactly one match.
Adding the saved reflog tips instead reached the tree under `package/linter/monochromatic-lint/src`
in `4ee6b1e7ed` and `3f29a334da` from December 6.
The corresponding directory in `52cf9920b5` on `main` uses tree `6223f3e29f`.
Sorting the NUL-delimited recursive `git ls-tree` records of each directory and comparing them with `cmp`
gave identical paths,
modes and object IDs.
The probe left all reflogs and objects intact.
It gives no reason to skip other findings.
This record is unapproved.
